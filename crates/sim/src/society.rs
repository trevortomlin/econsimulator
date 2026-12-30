//! Government budgets and behavior, population, mobility, unrest and research for one nation.

use crate::economy::{modernity, transport_tech, Work, PARTICIPATION};
use crate::guess::G;
use crate::policy::{Gov, ALL as POLICIES_ALL, P, POLICIES};
use crate::rng::Rng;
use crate::rules::{rule_of, Ch, Pays, RULES};
use crate::stats::S;
use crate::tech::{available, era_of, has, ALL, FRONTIER_COST, T, TECHS};
use crate::types::good::*;
use crate::types::*;

/// Moves a share of one group into another, along with its money.
pub fn shift(pop: &mut [Pop; NC], from: usize, to: usize, share: f64) {
    let share = share.clamp(0.0, 0.5);
    let q = &mut pop[from];
    let (n, money, equity, income) = (
        q.n * share,
        q.money.max(0.0) * share,
        q.equity * share,
        q.income * share,
    );
    q.n -= n;
    q.money -= money;
    q.equity -= equity;
    q.income -= income;
    let d = &mut pop[to];
    d.n += n;
    d.money += money;
    d.equity += equity;
    d.income += income;
}

impl Nation {
    /// Pays transfers and wages, and adds state purchases to `gov` as money per good.
    pub fn run_budget(
        &mut self,
        regs: &mut [Region],
        w: &mut Work,
        gov: &mut [f64; NG],
        year: f64,
        dt: f64,
    ) {
        let gdp = self.flows.gdp.max(1e-6);
        let people: f64 = regs.iter().map(Region::people).sum::<f64>().max(1.0);
        let per_head = gdp / people;

        // Interest comes first.
        let owed = self.debt();
        let bond_rate = self.bond_rate();
        let limit = self.debt_limit() * gdp;
        let credit = if limit > 0.0 {
            let line = if self.local.is_some() { 2.5 } else { 0.15 };
            line * gdp * dt * (1.0 - owed / limit).clamp(0.0, 1.0)
        } else {
            0.0
        };
        // When lenders walk away in a slump, a central bank with its own money pays the bills.
        let labor: f64 = regs.iter().flat_map(|r| r.labor).sum::<f64>().max(1.0);
        let slump = self.flows.jobless / labor - self.usual_jobless;
        let credit = if self.fiat() && slump > 0.02 {
            credit + (8.0 * (slump - 0.01).max(0.0)).min(0.6) * self.p(P::CentralBank) * gdp * dt
        } else {
            credit
        };
        if owed > self.debt_central {
            // A central bank that has sold more bonds than it owned has lent that money to banks.
            // What they pay for it goes to the state.
            let lent = (-self.debt_central).max(0.0);
            let due = (owed - self.debt_central - lent) * bond_rate * dt;
            let paid = ((self.treasury.max(0.0) + credit) / due.max(1e-12)).min(1.0);
            self.missed_interest = paid < 0.6;
            let bond_rate = bond_rate * paid;
            let public = self.debt_public * bond_rate * dt;
            self.treasury -= public;
            // Interest that only makes up for inflation is not income, and savers put it back. So
            // do funds and foreigners with much of the rest.
            let eaten = (self.inflation / bond_rate.max(1e-6)).clamp(0.0, 1.0);
            let kept = self.fiat() as u8 as f64;
            let back = public * (eaten + (1.0 - eaten) * 0.5) * kept;
            self.pay_owners(regs, public - back);
            self.save_for_owners(regs, back);
            for b in &mut self.banks {
                let x = b.bonds * bond_rate * dt;
                self.treasury -= x;
                b.equity += x;
            }
            let size: f64 = self.banks.iter().map(|b| b.loans + b.bonds).sum();
            for b in &mut self.banks {
                let x = lent * bond_rate * dt * (b.loans + b.bonds) / size.max(1e-9);
                self.treasury += x;
                b.equity -= x;
            }
            self.flows.spent += (owed - self.debt_central - lent) * bond_rate * dt;
        }

        let mut jobless_total = 0.0;
        let mut jobless = vec![0.0; regs.len()];
        let mut avg_wage = vec![0.0; regs.len()];
        for (ri, r) in regs.iter().enumerate() {
            let e: f64 = r.employed.iter().sum();
            avg_wage[ri] = (0..NW).map(|c| r.employed[c] * r.wage[c]).sum::<f64>() / e.max(1.0);
            let on_land = (w.idle_value[ri] / 0.5).min(1.0);
            jobless[ri] = w.idle[ri].iter().sum::<f64>() * (1.0 - on_land);
            jobless_total += jobless[ri];
        }
        // Half of those a pandemic keeps home are laid off, and furloughs count as unemployment.
        let home = self.shock(ShockKind::Pandemic).clamp(0.0, 0.8);
        let labor: f64 = regs.iter().flat_map(|r| r.labor).sum();
        self.flows.jobless = jobless_total + 0.5 * home * labor;

        let wage0 = regs.iter().map(|r| r.wage[0] * r.pop[0].n).sum::<f64>()
            / regs.iter().map(|r| r.pop[0].n).sum::<f64>().max(1.0);
        let army_pay = self.soldiers * wage0 * dt;
        let arms = (self.p(P::Military) * gdp * dt - army_pay).max(0.0);
        let cat = |p: P| self.p(p) * gdp * dt;
        let (infra, edu, res, health, train) = (
            cat(P::Infrastructure),
            cat(P::Education),
            cat(P::Research),
            cat(P::Health)
                + (self.elder_care(year) + self.rules.on(Ch::HealthBill)).max(-self.p(P::Health))
                    * gdp
                    * dt,
            cat(P::Retraining),
        );
        // States and cities run most schools, roads and public health.
        let kept = 1.0 + self.state_spending() * gdp * dt / (infra + edu + health).max(1e-9);
        let [infra, edu, health] = [infra, edu, health].map(|x| x * kept.max(0.2));
        let (benefit, ubi, nit, relief, jobs) = (
            self.jobless_benefit(),
            self.p(P::Ubi) * per_head,
            self.p(P::NegativeTax) * per_head,
            self.p(P::FoodRelief),
            self.p(P::JobGuarantee),
        );
        let checks = self.p(P::Checks) * per_head;
        let old = self.local.as_ref().map_or(0.0, |l| l.old);
        let pension = (self.pension() * old + self.p(P::Childcare)) * per_head;
        let mut heads = [0.0; NC];
        for r in regs.iter() {
            for c in 0..NC {
                heads[c] += r.pop[c].n;
            }
        }
        // Programs from the table of rules: cash per person, purchases, and shares for savers.
        let mut cash = [0.0; NC];
        let mut buys = [0.0; NG];
        let (mut deals, mut shares) = (0.0, 0.0);
        for r in RULES {
            let money = self.outlay(r) * gdp;
            match &r.pays {
                Pays::Cash(w) => {
                    let all: f64 = (0..NC).map(|c| w[c] * heads[c]).sum();
                    for c in 0..NC {
                        cash[c] += money * w[c] / all.max(1.0);
                    }
                }
                Pays::Buys(mix) => {
                    for &(g, part) in *mix {
                        let g = if w.avail[g] { g } else { SERVICE };
                        buys[g] += money * part * dt;
                    }
                }
                Pays::Owners => deals += money,
                Pays::Shares => shares += money * dt,
                Pays::Sector(_) | Pays::Nothing => {}
            }
        }
        cash[NC - 1] += deals / heads[NC - 1].max(1.0);
        let bought: f64 = buys.iter().sum();
        let aid = self.sector_aid().iter().sum::<f64>() * gdp;
        let transfer = |r: &Region, ri: usize, c: usize| -> f64 {
            let q = &r.pop[c];
            let mut x = (ubi + checks + pension + cash[c]) * q.n;
            x += 0.5 * (nit * q.n - q.income).max(0.0);
            x += relief * (0.95 - q.food).max(0.0) * q.n * self.price[FOOD];
            if c < NW {
                let idle: f64 = w.idle[ri].iter().sum::<f64>().max(1e-9);
                let mine = jobless[ri] * w.idle[ri][c] / idle;
                x += mine * (1.0 - jobs) * benefit * avg_wage[ri];
                x += mine * jobs * 0.75 * avg_wage[ri];
            }
            x * dt
        };
        let mut transfers = 0.0;
        for (ri, r) in regs.iter().enumerate() {
            for c in 0..NC {
                transfers += transfer(r, ri, c);
            }
        }
        let works = cat(P::Stimulus) + cat(P::GreenSubsidy);
        let space = cat(P::SpaceProgram);
        let total = army_pay
            + arms
            + infra
            + edu
            + res
            + health
            + train
            + works
            + space
            + transfers
            + bought
            + shares;
        let interest = (owed - self.debt_central.max(0.0)) * bond_rate;
        self.flows.wanted += (total / dt + interest + aid - self.flows.wanted) * ease(1.5, dt);
        let have = (self.treasury - 0.04 * self.flows.revenue + credit).max(0.0);
        let k = (have / total.max(1e-9)).min(1.0);

        let mut paid = vec![[0.0; NC]; regs.len()];
        for (ri, r) in regs.iter().enumerate() {
            for c in 0..NC {
                paid[ri][c] = transfer(r, ri, c) * k;
            }
        }
        let soldiers_home: f64 = regs.iter().map(|r| r.pop[0].n).sum::<f64>().max(1.0);
        for (ri, r) in regs.iter_mut().enumerate() {
            for c in 0..NC {
                let mut x = paid[ri][c];
                if c == 0 {
                    x += army_pay * k * r.pop[0].n / soldiers_home;
                }
                r.pop[c].money += x;
                r.pop[c].step_income += x;
                self.treasury -= x;
            }
            // Public works count as jobs.
            let idle: f64 = w.idle[ri].iter().sum::<f64>().max(1e-9);
            for c in 0..NW {
                r.employed[c] += jobless[ri] * jobs * k * w.idle[ri][c] / idle;
            }
        }
        let know = if w.avail[KNOW] { KNOW } else { SERVICE };
        gov[MANUF] += (0.40 * arms + 0.15 * health + 0.35 * works) * k;
        gov[MACHINE] += (0.35 * arms + 0.70 * infra + 0.25 * works + 0.5 * space) * k;
        gov[METAL] += if w.avail[METAL] { 0.10 * arms * k } else { 0.0 };
        gov[FOOD] += 0.15 * arms * k;
        gov[SERVICE] += (0.40 * works + 0.30 * infra + 0.40 * edu + 0.65 * health) * k;
        gov[know] += (0.60 * edu + res + 0.20 * health + train + 0.5 * space) * k;
        for g in 0..NG {
            gov[g] += buys[g] * k;
        }
        if shares > 0.0 {
            // The state puts money into the savings pool and hands out the shares.
            let paid = shares * k;
            let working: f64 = heads[..NW].iter().sum::<f64>().max(1.0);
            for q in regs.iter_mut().flat_map(|r| &mut r.pop[..NW]) {
                q.equity += paid / self.share_price * q.n / working;
            }
            self.pool += paid;
            self.treasury -= paid;
        }
        self.flows.spent += total * k;

        // Effects follow what was actually bought, measured against the size of the economy.
        let e = ease(1.0, dt);
        let share = |x: f64| x * k / (gdp * dt);
        let f = &mut self.flows;
        f.education += (share(edu) * self.fill[know] - f.education) * e;
        f.research += (share(res) * self.fill[know] - f.research) * e;
        f.health += (share(health) * self.fill[SERVICE] - f.health) * e;
        f.retraining += (share(train) * self.fill[know] - f.retraining) * e;
        let arms_bought = 0.75 * arms * k * self.fill[MANUF] / self.price[MANUF];
        self.equipment += arms_bought - self.equipment * 0.12 * dt;
        let built = 0.7 / self.rules.times(Ch::InfraCost) * infra * k * self.fill[MACHINE]
            / self.price[MACHINE];
        let crew: f64 = jobless_total * jobs * k * dt;
        for r in regs.iter_mut() {
            let part = r.people() / people;
            // Per worker of land, so big regions need more roads.
            let scale = (r.land * 0.25 + r.people() * 0.06).max(500.0);
            r.infra += (built + 0.3 * crew) * part / scale - r.infra * 0.03 * dt;
            r.infra = r.infra.clamp(0.0, 12.0);
        }
    }

    fn bond_rate(&self) -> f64 {
        if let Some(l) = &self.local {
            return l.debt_rate;
        }
        let ratio = self.debt() / self.flows.gdp.max(1e-6);
        self.policy_rate + 0.005 + 0.02 * (ratio - 0.6).clamp(0.0, 5.0)
    }

    /// Unemployment pay as a share of the average wage, counting how many get it.
    pub fn jobless_benefit(&self) -> f64 {
        (self.p(P::Unemployment) * (1.0 + self.rules.on(Ch::BenefitReach))).min(0.95)
    }

    /// Largest debt, in years of GDP, that lenders accept.
    fn debt_limit(&self) -> f64 {
        if self.local.is_some() {
            // The world wants dollars, so lenders bear more. Estimates run from 1.75 to 2.1.
            2.6
        } else if has(self.tech, T::Fiat) {
            2.2
        } else if has(self.tech, T::JointStock) {
            1.1
        } else if has(self.tech, T::Banking) {
            0.25
        } else {
            0.0
        }
    }

    pub(crate) fn pay_owners(&mut self, regs: &mut [Region], amount: f64) {
        let held: f64 = regs.iter().flat_map(|r| &r.pop).map(|q| q.equity).sum();
        if held <= 0.0 {
            self.pool += amount;
            return;
        }
        for q in regs.iter_mut().flat_map(|r| &mut r.pop) {
            let x = amount * q.equity / held;
            q.money += x;
            q.step_income += x;
        }
    }

    /// Adds money to the savings pool in the name of those who own shares already.
    fn save_for_owners(&mut self, regs: &mut [Region], amount: f64) {
        self.pool += amount;
        let held: f64 = regs.iter().flat_map(|r| &r.pop).map(|q| q.equity).sum();
        if held > 0.0 {
            let k = amount / self.share_price / held;
            for q in regs.iter_mut().flat_map(|r| &mut r.pop) {
                q.equity += q.equity * k;
            }
        }
    }

    /// Returns bond money to the people who hold savings.
    pub fn repay_savers(&mut self, regs: &mut [Region], amount: f64) {
        let held: f64 = regs.iter().flat_map(|r| &r.pop).map(|q| q.equity).sum();
        if held <= 0.0 {
            self.pool += amount;
            return;
        }
        for q in regs.iter_mut().flat_map(|r| &mut r.pop) {
            q.money += amount * q.equity / held;
        }
    }

    /// Sells or repays bonds, taxes wealth, and defaults when debt cannot be served.
    pub fn run_debt(&mut self, regs: &mut [Region], dt: f64) {
        let gdp = self.flows.gdp.max(1e-6);
        let wealth_tax = self.p(P::WealthTax) * dt;
        if wealth_tax > 0.0 {
            for r in regs.iter_mut() {
                let q = &mut r.pop[4];
                let due = (q.money.max(0.0) + q.equity * self.share_price) * wealth_tax;
                let x = due.min(q.money.max(0.0) * 0.5);
                q.money -= x;
                self.treasury += x;
                self.flows.taken += x;
            }
        }
        let (rich, all) = (self.rules.on(Ch::Levy), self.rules.on(Ch::Fee));
        self.levy(regs, rich, [0.0, 0.0, 0.0, 0.3, 1.0], dt);
        self.levy(regs, all, [1.0; NC], dt);
        let home_tax = self.p(P::PropertyTax) * dt;
        if home_tax > 0.0 {
            // Homes are worth about a year and a half of GDP, spread much like income.
            let due = 1.5 * gdp * self.house_price * home_tax;
            let income: f64 = regs
                .iter()
                .flat_map(|r| &r.pop)
                .map(|q| q.income.max(0.0))
                .sum::<f64>()
                .max(1e-9);
            for q in regs.iter_mut().flat_map(|r| &mut r.pop) {
                let x = (due * q.income.max(0.0) / income).min(q.money.max(0.0) * 0.5);
                q.money -= x;
                self.treasury += x;
                self.flows.taken += x;
            }
        }
        let fund = self.p(P::WealthFund) * dt;
        if fund > 0.0 {
            for q in regs.iter_mut().flat_map(|r| &mut r.pop) {
                let x = q.equity * fund;
                q.equity -= x;
                self.fund_equity += x;
            }
        }

        let limit = self.debt_limit();
        // Planned borrowing happens every year. Beyond it the state borrows only when it runs dry.
        let plan = self.p(P::Deficit) * gdp * dt;
        let short = (-self.treasury).max(plan.min(0.5 * self.flows.revenue - self.treasury));
        if short > 0.0 && limit > 0.0 {
            // Lenders stop once debt is far past what they consider safe.
            let room = (1.3 * limit * gdp - self.debt()).max(0.0);
            let mut need = short.min(room);
            let print = need * self.p(P::MoneyFinance);
            self.base_money += print;
            self.debt_central += print;
            self.treasury += print;
            need -= print;
            // Banks take part of a new issue with money of their own making. Savers take the rest,
            // which leaves them less to invest. What savers cannot carry goes back to the banks.
            let equity: f64 = self.banks.iter().map(|b| b.equity.max(0.0)).sum();
            // They want a limited share of all public debt.
            let held: f64 = self.banks.iter().map(|b| b.bonds).sum();
            let banks = if self.fiat() {
                0.5 * (1.0 - held / (0.35 * self.debt()).max(1e-9)).clamp(0.0, 1.0)
            } else {
                0.0
            };
            for (part, savers) in [(banks, false), (1.0, true), (1.0, false)] {
                let want = need * part;
                if savers {
                    let x = want.min(self.pool.max(0.0) * 0.5);
                    self.pool -= x;
                    self.debt_public += x;
                    self.treasury += x;
                    need -= x;
                } else if equity > 0.0 {
                    for b in &mut self.banks {
                        let x = (want * b.equity.max(0.0) / equity)
                            .min((b.equity.max(0.0) * 15.0 - b.bonds).max(0.0));
                        b.bonds += x;
                        self.treasury += x;
                        need -= x;
                    }
                }
            }
        }
        // A state that nobody will lend to pays with the printing press.
        let hole = -self.treasury - 0.1 * gdp;
        if hole > 0.0 {
            self.base_money += hole;
            self.debt_central += hole;
            self.treasury += hole;
        }
        // States that plan to borrow keep a cushion instead of paying debt down.
        let cushion = if plan > 0.0 { 0.7 } else { 0.25 };
        let spare = (self.treasury - cushion * self.flows.revenue).max(-plan);
        // Debt to the central bank costs nothing, so only market debt is worth repaying.
        let market = self.debt() - self.debt_central;
        let central = if self.fiat() { 0.0 } else { self.debt_central };
        let debt = market + central;
        // Other governments cut taxes when money piles up. In America taxes are law, so a state with
        // little debt left sends its surplus back, as in 2001. Kept idle it would drain the economy.
        let back = if self.local.is_some() {
            (1.0 - market / (0.3 * gdp)).clamp(0.0, 1.0) * spare.max(0.0) * ease(0.7, dt)
        } else {
            0.0
        };
        if back > 0.0 {
            let people: f64 = regs.iter().map(Region::people).sum::<f64>().max(1.0);
            self.treasury -= back;
            self.flows.spent += back;
            for q in regs.iter_mut().flat_map(|r| &mut r.pop) {
                let x = back * q.n / people;
                q.money += x;
                q.step_income += x;
            }
        }
        let spare = spare - back;
        if spare > 0.0 && debt > 0.0 {
            let x = (spare * ease(0.7, dt)).max(-plan).min(debt);
            let k = x / debt;
            let public = self.debt_public * k;
            self.debt_public -= public;
            self.treasury -= public;
            self.repay_savers(regs, public);
            let central = central * k;
            self.debt_central -= central;
            self.base_money -= central;
            self.treasury -= central;
            for b in &mut self.banks {
                let y = b.bonds * k;
                b.bonds -= y;
                self.treasury -= y;
            }
        }

        let debt = self.debt();
        let interest = (debt - self.debt_central.max(0.0)) * self.bond_rate();
        let strain = interest / self.flows.revenue.max(1e-6);
        let over = debt / gdp > limit * 1.4 + 0.1;
        // Rich states with their own central bank can carry far more interest.
        let trust = 0.45 + 0.6 * modernity(self.tech) * self.p(P::CentralBank);
        let forced = std::mem::take(&mut self.missed_interest) || over;
        if debt > 0.05 * gdp && (forced || strain > trust && self.rng.event(0.8, dt)) {
            self.debt_public *= 0.4;
            self.debt_central *= 0.4;
            for b in &mut self.banks {
                let x = b.bonds * 0.6;
                b.bonds -= x;
                b.equity -= x;
                self.credit_seen -= x;
            }
            self.panic = (self.panic + 0.4).min(1.0);
            self.legitimacy *= 0.8;
            self.log
                .push((EventKind::Finance, "defaulted on its public debt".into()));
        }
    }

    /// Sets policies the way this kind of government would, unless overridden.
    pub fn govern(&mut self, regs: &[Region], at_war: bool, cx: &Ctx) {
        let (warming, year, dt) = (cx.warming, cx.year, cx.dt);
        let m = modernity(self.tech);
        let people: f64 = regs.iter().map(Region::people).sum::<f64>().max(1.0);
        let avg = |f: &dyn Fn(&Region) -> f64| {
            regs.iter().map(|r| f(r) * r.people()).sum::<f64>() / people
        };
        let unrest = avg(&|r| r.unrest);
        let labor: f64 = regs.iter().flat_map(|r| r.labor).sum::<f64>().max(1.0);
        let jobless = self.flows.jobless / labor;
        let voice = self.gov.voice();
        let auto_office = (0..NG).map(|s| self.automation[s][2]).sum::<f64>() / NG as f64;

        let revenue = self.flows.revenue.max(1e-6);
        let borrow = self.p(P::Deficit) * self.flows.gdp;
        let gap =
            (self.flows.wanted * 1.01 + 0.01 * self.debt() - borrow).max(0.1 * revenue) / revenue;
        // Large reserves lead to tax cuts, empty coffers to tax rises.
        let reserve = (1.05 - 0.35 * (self.treasury / revenue)).clamp(0.6, 1.08);
        // Revenue figures lag, so compare them with the equally lagged rate that raised them.
        self.effort_lag += (self.tax_effort - self.effort_lag) * ease(1.2, dt);
        let goal = (self.effort_lag * (gap * reserve).clamp(0.4, 2.0)).clamp(0.1, 2.6);
        self.tax_effort += (goal - self.tax_effort) * ease(0.84, dt);

        // Income, profit, sales, land, tariff; then military, infrastructure, education,
        // research, health at full development.
        let (tax, spend): ([f64; 5], [f64; 5]) = match self.gov {
            Gov::Tribe => ([0.02, 0.0, 0.0, 0.04, 0.0], [0.02, 0.004, 0.0, 0.0, 0.0]),
            Gov::Despotism => (
                [0.05, 0.03, 0.02, 0.14, 0.08],
                [0.05, 0.02, 0.003, 0.001, 0.002],
            ),
            Gov::Feudal => (
                [0.04, 0.03, 0.02, 0.10, 0.12],
                [0.05, 0.008, 0.002, 0.001, 0.002],
            ),
            Gov::Monarchy => (
                [0.07, 0.07, 0.04, 0.12, 0.18],
                [0.05, 0.02, 0.012, 0.004, 0.01],
            ),
            Gov::Republic => (
                [0.07, 0.07, 0.05, 0.06, 0.06],
                [0.03, 0.03, 0.03, 0.007, 0.02],
            ),
            Gov::Democracy => (
                [0.20, 0.22, 0.09, 0.05, 0.04],
                [0.022, 0.035, 0.055, 0.012, 0.07],
            ),
            Gov::Authoritarian => (
                [0.15, 0.18, 0.08, 0.08, 0.15],
                [0.05, 0.04, 0.035, 0.009, 0.035],
            ),
            Gov::Command => (
                [0.22, 0.55, 0.12, 0.10, 0.5],
                [0.09, 0.06, 0.055, 0.015, 0.05],
            ),
        };
        let mut t = crate::rules::neutral_policies();
        let mut set = |p: P, v: f64| t[p as usize] = v;
        let e = self.tax_effort;
        let g = self.gov as usize;
        set(P::StateFaith, [0.4, 0.7, 0.9, 0.8, 0.3, 0.1, 0.3, 0.0][g]);
        set(
            P::FaithFreedom,
            [0.6, 0.4, 0.2, 0.3, 0.6, 0.95, 0.5, 0.2][g],
        );
        set(P::Slavery, self.slavery_custom());
        set(
            P::ColonyRule,
            if has(self.tech, T::Radio) { 0.3 } else { 0.7 },
        );
        set(P::Alliances, 0.5);
        set(P::Aggression, 0.5);
        set(P::IncomeTax, tax[0] * e);
        set(P::ProfitTax, tax[1] * e);
        set(P::SalesTax, tax[2] * e);
        set(P::LandTax, tax[3] * e * (1.0 - 0.6 * m));
        set(P::Tariff, tax[4] * (1.0 - 0.4 * m) * e.min(1.2));
        set(
            P::CarbonTax,
            (0.35 * voice * (warming - 0.5).max(0.0)).min(0.9),
        );
        set(
            P::Military,
            if at_war {
                spend[0] * 2.0 + 0.07 + 0.08 * m
            } else {
                spend[0]
            },
        );
        let grow = 0.35 + 0.65 * m;
        set(P::Infrastructure, spend[1]);
        set(P::Education, spend[2] * grow);
        set(P::Research, spend[3] * grow);
        set(P::Health, spend[4] * grow);
        set(
            P::FoodRelief,
            (0.1 + 0.6 * voice * m + 0.3 * unrest).min(0.95),
        );
        set(P::Unemployment, m * (0.12 + 0.45 * voice));
        // Large lasting joblessness pushes governments toward broad income support.
        let need = (jobless - 0.10).max(0.0) * (0.3 + voice);
        set(
            P::Ubi,
            if m > 0.8 {
                (need * 0.9 + 0.25 * (unrest - 0.45).max(0.0)).min(0.35)
            } else {
                0.0
            },
        );
        set(P::WageSubsidy, (need * 0.4).min(0.2));
        set(P::MinWage, 0.40 * voice * m);
        let fiat = has(self.tech, T::Fiat);
        let slump = (jobless - self.usual_jobless).clamp(-0.02, 0.15);
        // Since the end of metal money most states run small deficits, and larger ones in slumps.
        set(
            P::Deficit,
            if at_war {
                0.06 + 0.06 * m
            } else if fiat {
                (0.028 + 0.5 * slump).clamp(0.0, 0.1)
            } else {
                0.0
            },
        );
        set(
            P::Stimulus,
            if fiat { (0.35 * slump).max(0.0) } else { 0.0 },
        );
        set(
            P::Unions,
            if self.gov == Gov::Command {
                0.1
            } else {
                0.55 * voice * m
            },
        );
        set(P::Regulation, m * (0.1 + 0.5 * voice));
        set(
            P::StateOwnership,
            match self.gov {
                Gov::Command => 0.9,
                Gov::Authoritarian => 0.25 * m,
                _ => 0.06 * m,
            },
        );
        set(
            P::PriceControls,
            if self.gov == Gov::Command { 0.7 } else { 0.0 },
        );
        set(P::CentralBank, if fiat { 0.95 } else { 0.4 });
        set(P::GoldStandard, if fiat { 0.0 } else { 1.0 });
        set(P::DepositInsurance, if fiat { 0.9 } else { 0.0 });
        set(
            P::Qe,
            if self.policy_rate < 0.005 && fiat {
                0.04
            } else {
                0.0
            },
        );
        set(P::SpaceProgram, 0.003 * m);
        set(P::GreenSubsidy, 0.004 * voice * (warming - 0.5).max(0.0));
        set(
            P::WorkWeek,
            (60.0 - 22.0 * m * (0.5 + 0.5 * voice) - 25.0 * need).max(28.0),
        );
        set(
            P::JobGuarantee,
            if self.gov == Gov::Command {
                0.85
            } else {
                (need * 0.6).min(0.3)
            },
        );
        set(P::Retraining, (0.002 * m + need * 0.03).min(0.015));
        set(P::AutomationTax, (need * 0.6).min(0.5));
        set(P::ComputeTax, (need * 0.8).min(0.4));
        set(P::WealthTax, 0.006 * voice * m + 0.02 * need);
        set(P::WealthFund, (need * 0.03).min(0.015));
        set(
            P::AiOfficeCap,
            (1.0 - 0.8 * (unrest - 0.5).max(0.0) * auto_office).max(0.5),
        );
        set(P::AiPhysicalCap, 1.0);
        set(P::AiSlowdown, (0.05 + unrest * 0.3 * voice).min(0.4));
        set(
            P::NationalizeAi,
            if self.gov == Gov::Command { 1.0 } else { 0.0 },
        );
        set(P::Antitrust, m * (0.15 + 0.35 * voice));
        let open = match self.gov {
            Gov::Republic => 0.95,
            Gov::Democracy => 0.9,
            Gov::Command => 0.35,
            Gov::Tribe => 0.6,
            _ => 0.65,
        };
        set(P::Openness, open);
        set(P::Immigration, open * 0.5 * (1.0 - need).max(0.2));
        set(P::InflationTarget, 0.02);
        set(P::BankCapital, 0.07 + 0.03 * self.panic + 0.02 * m);
        set(P::Bailouts, 0.35 + 0.5 * m);
        set(
            P::MoneyFinance,
            if at_war {
                0.5
            } else {
                0.05 + 0.15 * (1.0 - self.legitimacy)
            },
        );

        // Whether laws need votes must be settled before any other law comes up.
        if let Some(v) = self.overrides[P::LawFights as usize] {
            self.policy[P::LawFights as usize] = v.clamp(0.0, 1.0);
        }
        self.press_owners(jobless, dt);
        let speed = ease(if at_war { 1.2 } else { 0.35 }, dt);
        for &p in POLICIES_ALL {
            let i = p as usize;
            let d = &POLICIES[i];
            // What a real government did in a replay counts, whatever the tech tree says.
            let locked = d.tech.is_some_and(|q| !has(self.tech, q));
            if locked && self.scripted[i].is_none() {
                // A cap that is not yet relevant must not start out binding.
                self.policy[i] = match p {
                    P::AiOfficeCap | P::AiPhysicalCap => 1.0,
                    P::BankCapital => 0.08,
                    _ => rule_of(p).map_or(0.0, |r| r.neutral(false)),
                };
                continue;
            }
            let chosen = self.overrides[i].map(|v| v.clamp(d.min, d.max));
            let chosen = chosen.map(|v| self.pass_law(p, v, year, dt));
            let given = self.scripted[i].map(|v| v + self.agenda(p));
            self.policy[i] = match chosen.or(given) {
                Some(v) => (v * self.lobbied(p)).clamp(d.min, d.max),
                None => {
                    let k = if d.group == "Taxes" {
                        ease(3.0, dt)
                    } else {
                        speed
                    };
                    (self.policy[i] + (t[i] - self.policy[i]) * k).clamp(d.min, d.max)
                }
            };
        }

        let wage0 = avg(&|r| r.wage[0]).max(1e-9);
        let workers: f64 = regs.iter().map(|r| r.pop[0].n).sum::<f64>() * PARTICIPATION;
        let most = if at_war { 0.16 } else { 0.05 };
        let goal = (0.45 * self.p(P::Military) * self.flows.gdp / wage0).min(workers * most);
        self.soldiers += (goal - self.soldiers) * ease(1.2, dt);

        self.gov_age += dt;
        let hunger = avg(&|r| (1.0 - r.pop[0].food).max(0.0));
        let calm = 1.0 - unrest - 0.5 * hunger - 0.4 * self.exhaustion;
        self.legitimacy += (calm.clamp(0.0, 1.0) - self.legitimacy) * ease(0.15, dt);
        if !at_war {
            self.exhaustion *= (-0.35 * dt).exp();
        }
        self.maybe_reform(unrest, avg(&|r| r.literacy), cx.wild, dt);
    }

    /// Owners who live off machines spend part of it on keeping their gains. Voters who lost their
    /// jobs push back, and limits on campaign money help them.
    fn press_owners(&mut self, jobless: f64, dt: f64) {
        if !has(self.tech, T::MachineLearning) {
            return;
        }
        let labor = self.flows.wages / self.flows.gdp.max(1e-9);
        let rich = ((0.6 - labor) / 0.4).clamp(0.0, 1.0);
        let anger = (jobless - self.usual_jobless).clamp(0.0, 0.1) * 5.0 * self.gov.voice();
        let limits = 1.0 - 0.6 * self.p(P::CampaignLimits);
        let goal = self.guess.of(G::Lobby) * rich * limits * (1.0 - anger);
        self.lobby += (goal.clamp(0.0, 0.9) - self.lobby) * ease(0.3, dt);
    }

    /// Share of a law that survives the lobbyists of the owners it would cost.
    fn lobbied(&self, p: P) -> f64 {
        match p {
            P::AutomationTax | P::ComputeTax | P::WealthTax | P::WealthFund | P::NationalizeAi => {
                1.0 - self.lobby
            }
            _ => 1.0,
        }
    }

    fn maybe_reform(&mut self, unrest: f64, literacy: f64, wild: bool, dt: f64) {
        let era = era_of(self.tech);
        let old = self.gov;
        let mut violent = false;
        if !wild && unrest > 0.5 && self.gov_age > 6.0 && self.rng.event((unrest - 0.5) * 0.5, dt) {
            violent = true;
            self.gov = self.regime(literacy, false);
        } else if self.gov_age > 40.0 {
            let next = match self.gov {
                Gov::Tribe if has(self.tech, T::Writing) => Some((Gov::Despotism, 0.02)),
                Gov::Despotism if has(self.tech, T::Plough) => Some((Gov::Feudal, 0.012)),
                Gov::Despotism if has(self.tech, T::Law) => Some((Gov::Republic, 0.0015)),
                Gov::Feudal if has(self.tech, T::Gunpowder) => Some((Gov::Monarchy, 0.02)),
                Gov::Feudal if has(self.tech, T::Banking) => Some((Gov::Republic, 0.003)),
                Gov::Monarchy | Gov::Republic | Gov::Authoritarian
                    if era >= 4 && literacy > 0.45 =>
                {
                    Some((Gov::Democracy, 0.03 * (literacy - 0.35)))
                }
                Gov::Command if era >= 5 => Some((Gov::Authoritarian, 0.012)),
                _ => None,
            };
            if let Some((g, rate)) = next {
                if self.rng.event(rate, dt) {
                    self.gov = g;
                }
            }
        }
        if self.gov != old {
            self.gov_age = 0.0;
            self.legitimacy = if violent { 0.45 } else { 0.7 };
            let how = if violent {
                "had a revolution and became a"
            } else {
                "reformed into a"
            };
            self.log.push((
                EventKind::Politics,
                format!("{how} {}", self.gov.name().to_lowercase()),
            ));
        }
    }

    /// What a violent change of power leads to. Workers' risings more often end in planning.
    fn regime(&mut self, literacy: f64, workers: bool) -> Gov {
        let x = self.rng.f();
        match era_of(self.tech) {
            0 | 1 => Gov::Despotism,
            2 if x < 0.6 => Gov::Feudal,
            2 => Gov::Monarchy,
            3 if x < 0.6 => Gov::Monarchy,
            3 => Gov::Republic,
            _ if x < 0.35 + 0.3 * literacy - if workers { 0.2 } else { 0.0 } => Gov::Democracy,
            _ if x < if workers { 0.55 } else { 0.80 } => Gov::Authoritarian,
            _ => Gov::Command,
        }
    }

    /// Rebels take power.
    pub fn revolution(&mut self, workers: bool) {
        let literacy = self.stats.get(S::Literacy as usize).copied();
        self.gov = self.regime(literacy.unwrap_or(0.3) as f64, workers);
        self.gov_age = 0.0;
        self.legitimacy = 0.45;
        self.log.push((
            EventKind::Politics,
            format!(
                "had a revolution and became a {}",
                self.gov.name().to_lowercase()
            ),
        ));
    }

    /// Births, deaths, schooling, mobility between occupations and regions, and unrest.
    pub fn live(&mut self, regs: &mut [Region], culture: &Culture, dt: f64) {
        let m = modernity(self.tech);
        let people: f64 = regs.iter().map(Region::people).sum::<f64>().max(1.0);
        let med = crate::empire::cures(self.tech).max(self.cures);
        let care = 1.0 + (self.flows.health / 0.05).min(2.0) * 0.35;
        let medicine = (-0.72 * med * care.min(1.7)).exp();
        let gini = self
            .stats
            .get(crate::stats::S::Gini as usize)
            .copied()
            .unwrap_or(0.4) as f64;
        let burden = (self.flows.revenue / self.flows.gdp.max(1e-6)).min(0.8);
        let school = self.flows.education;
        let print = has(self.tech, T::Printing) as u8 as f64;
        let id = self.id as usize;
        let (mut births, mut deaths) = (0.0, 0.0);
        let rules = self.p(P::Regulation);
        let sick = self.shock(ShockKind::Pandemic).clamp(0.0, 0.8);
        // Big empires are hard to hold together without good transport.
        let span = 9.0 + 22.0 * transport_tech(self.tech);
        let reach = 0.10 * (regs.len() as f64 / span).max(1.0).ln();

        // Share of each occupation's tasks that machines do, over the whole economy.
        let size = self.flows.sector.iter().sum::<f64>().max(1e-9);
        let replaced: [f64; NW] = std::array::from_fn(|c| {
            let tasks = |s: usize| self.automation[s][c] * self.flows.sector[s];
            (0..NG).map(tasks).sum::<f64>() / size
        });

        // Newspapers and schools teach people to think of themselves as nations.
        let late = has(self.tech, T::Printing) as u8 as f64 * m;
        let nation = self.guess.of(G::Nationalism) * late;

        // Minorities of another faith resent a state that favors the main one.
        let heretics = if self.faith > 0 {
            0.35 * self.zeal * (1.0 - self.p(P::FaithFreedom))
        } else {
            0.0
        };

        for r in regs.iter_mut() {
            let n = r.people();
            if n < 1.0 {
                continue;
            }
            let urban = 1.0
                - (r.sector_labor[FOOD] + r.sector_labor[WOOD]) / (n * PARTICIPATION)
                - r.labor
                    .iter()
                    .zip(r.employed)
                    .map(|(l, e)| l - e)
                    .sum::<f64>()
                    .max(0.0)
                    / (n * PARTICIPATION);
            let crowding = 0.10 * urban.clamp(0.0, 1.0) * medicine;
            for c in 0..NC {
                let q = &mut r.pop[c];
                if q.n < 1.0 {
                    q.n = q.n.max(0.0);
                    continue;
                }
                let living = q.living.clamp(0.1, 60.0);
                let starving = (0.92 - q.food).max(0.0);
                let death = (1.0 - self.long_life)
                    * 0.035
                    * medicine
                    * living.min(8.0).powf(-0.38)
                    * (1.0 + crowding)
                    + 0.006 * (1.0 + 0.25 * m * (0.5 - rules))
                    + 0.06 * sick
                    + 0.55 * starving * starving
                    + 0.03 * starving
                    + self.rule_deaths();
                // Fertility falls with schooling, wealth and city life. It also falls where children
                // survive, even in poor countries, because parents no longer need spare ones.
                let choice = r.literacy * 1.35 * (0.7 + (living / 10.0).min(0.8));
                let dev = 1.0 - 1.0 / (1.0 + choice.max(1.25 * (1.0 - medicine)).powi(3));
                let birth = 0.0435
                    * (1.0 + self.rules.on(Ch::Births))
                    * living.powf(0.28).clamp(0.45, 1.12)
                    * (1.0 - 0.94 * dev)
                    * (1.0 + 0.12 * (culture.tradition - 0.5));
                births += birth * q.n;
                deaths += death * q.n;
                if self.local.is_none() {
                    q.n *= ((birth - death) * dt).exp();
                }
            }

            let read = school * 58.0 * (0.3 + 0.7 * print) + 0.10 * print + 0.02;
            let goal = 1.0 - (-read * (1.0 + 0.8 * self.learning)).exp();
            let kept = if r.colony {
                self.guess.of(G::ColonySchools) * self.p(P::ColonyRule)
            } else {
                0.0
            };
            let goal = goal * (1.0 - kept.min(1.0)) * (1.0 - 0.5 * r.enslaved);
            r.literacy += (goal - r.literacy) * ease(0.035, dt);

            // People move toward occupations that pay more than the usual premium for training.
            let retrain = 1.0 + 60.0 * self.flows.retraining;
            let premium = [1.45, 1.35, 1.7];
            let access = [
                0.35 + r.literacy,
                0.1 + 1.2 * r.literacy,
                0.05 + 1.1 * r.literacy,
            ];
            let job = |r: &Region, c: usize| {
                let e = (r.employed[c] / r.labor[c].max(1.0)).clamp(0.05, 1.0);
                r.wage[c] * if c == 0 { 1.0 } else { e }
            };
            for c in 0..3 {
                if c > 0 && !has(self.tech, T::Writing) {
                    break;
                }
                let gain = (job(r, c + 1) / (job(r, c) * premium[c]).max(1e-12)).ln();
                if gain > 0.0 {
                    let rate = 0.035 * gain.min(1.5) * access[c] * retrain;
                    let room = 0.25 * r.pop[c + 1].n + 0.004 * r.pop[c].n;
                    let share = (rate * dt).min(room * dt.min(1.0) / r.pop[c].n.max(1.0));
                    shift(&mut r.pop, c, c + 1, share);
                } else {
                    let idle = 1.0 - r.employed[c + 1] / r.labor[c + 1].max(1.0);
                    let rate = 0.06 * (-gain).min(1.5) * (0.2 + idle) * retrain.min(2.5);
                    shift(&mut r.pop, c + 1, c, rate * dt);
                }
            }
            // Office workers whose tasks went to machines take whatever job there is, most of them
            // within two years, and most of it is manual.
            for c in 2..NW {
                let idle = 1.0 - r.employed[c] / r.labor[c].max(1.0);
                let lost = (idle - 0.03).max(0.0) * replaced[c];
                if lost > 0.0 {
                    shift(&mut r.pop, c, 1, 0.25 * lost * dt);
                    shift(&mut r.pop, c, 0, 0.45 * lost * dt);
                }
            }
            let owners = r.pop[4].n / n;
            let want = 0.018 + 0.012 * m;
            if owners < want {
                let from = if r.pop[3].n > r.pop[4].n { 3 } else { 1 };
                if r.pop[from].n > 1.0 {
                    let share = (want - owners) * n / r.pop[from].n * 0.05 * dt;
                    shift(&mut r.pop, from, 4, share.min(0.1));
                }
            } else {
                let share = (owners - want) / owners * 0.05 * dt;
                shift(&mut r.pop, 4, 1, share);
            }

            let hunger = (0.95 - r.pop[0].food).max(0.0);
            let labor: f64 = r.labor.iter().sum::<f64>().max(1.0);
            let local_jobless = {
                let idle = (labor - r.employed.iter().sum::<f64>()).max(0.0);
                let share = self.flows.jobless / (people * PARTICIPATION);
                (idle / labor).min(share * 2.0)
            };
            let foreign = 1.0 - r.culture[id] as f64;
            let relief = (r.pop[0].living / 3.0).min(1.0);
            let goal = 0.10
                + 1.6 * hunger
                + 1.1 * (local_jobless - 0.06).max(0.0) * (1.2 - 0.6 * relief)
                + 0.9 * (gini - 0.42).max(0.0)
                + 0.22 * foreign * (1.0 + nation * r.literacy)
                + 0.1 * r.colony as u8 as f64 * self.p(P::ColonyRule)
                + 0.25 * r.enslaved
                + heretics * (1.0 - r.religion[self.faith as usize] - r.religion[0]) as f64
                + 0.5 * (burden - 0.25 - 0.2 * m).max(0.0)
                + 0.30 * self.exhaustion
                + reach
                - 0.14 * (self.legitimacy - 0.5)
                - 0.025 * (r.pop[0].living.max(1.0).ln()).min(2.5);
            r.unrest += (goal.clamp(0.0, 1.0) - r.unrest) * ease(0.5, dt);

            // The ruling culture and the largest faith slowly gain followers.
            let pull = ease(0.0035 * (0.5 + r.literacy), dt) as f32;
            for (k, x) in r.culture.iter_mut().enumerate() {
                *x += ((k == id) as u8 as f32 - *x) * pull;
            }
        }
        if self.local.is_some() {
            return;
        }
        let e = ease(1.0, dt);
        self.flows.births += (births / people - self.flows.births) * e;
        self.flows.deaths += (deaths / people - self.flows.deaths) * e;
        self.migrate_inside(regs, m, dt);
    }

    fn migrate_inside(&mut self, regs: &mut [Region], m: f64, dt: f64) {
        if regs.len() < 2 {
            return;
        }
        let rate = (0.012 + 0.03 * m) * dt;
        for c in 0..NC {
            let score = |r: &Region| {
                let e = if c < NW {
                    (r.employed[c] / r.labor[c].max(1.0)).clamp(0.1, 1.0)
                } else {
                    1.0
                };
                let e = if c == 0 { 0.5 + 0.5 * e } else { e };
                (r.pop[c].living.max(0.05) * e * (1.0 - 0.5 * r.unrest) * (1.0 - 0.7 * r.occupied))
                    .max(1e-3)
            };
            let total: f64 = regs.iter().map(|r| r.pop[c].n).sum();
            if total < 1.0 {
                continue;
            }
            let mean = regs.iter().map(|r| score(r) * r.pop[c].n).sum::<f64>() / total;
            let mut moving = Pop::default();
            let mut pull = vec![0.0; regs.len()];
            for (i, r) in regs.iter_mut().enumerate() {
                let x = (score(r) / mean).ln();
                if x < 0.0 {
                    let bound = if c == 0 { r.enslaved } else { 0.0 };
                    let share = (rate * -x * 2.0).min(0.2) * (1.0 - bound);
                    let q = &mut r.pop[c];
                    let (n, money) = (q.n * share, q.money.max(0.0) * share);
                    let (equity, income) = (q.equity * share, q.income * share);
                    q.n -= n;
                    q.money -= money;
                    q.equity -= equity;
                    q.income -= income;
                    moving.n += n;
                    moving.money += money;
                    moving.equity += equity;
                    moving.income += income;
                } else {
                    pull[i] = x * (r.pop[c].n + 0.002 * total);
                }
            }
            let sum: f64 = pull.iter().sum();
            if moving.n <= 0.0 {
                continue;
            }
            for (i, r) in regs.iter_mut().enumerate() {
                let k = if sum > 0.0 {
                    pull[i] / sum
                } else {
                    1.0 / pull.len() as f64
                };
                let q = &mut r.pop[c];
                q.n += moving.n * k;
                q.money += moving.money * k;
                q.equity += moving.equity * k;
                q.income += moving.income * k;
            }
        }
    }

    /// Idea points per year.
    pub fn research_rate(&self, people: f64, literacy: f64, openness: f64) -> f64 {
        let science: f64 = [
            (T::Printing, 1.5),
            (T::Science, 3.0),
            (T::Steam, 1.5),
            (T::Electricity, 2.0),
            (T::Computers, 1.5),
            (T::Internet, 1.4),
        ]
        .iter()
        .filter(|(t, _)| has(self.tech, *t))
        .map(|(_, x)| x)
        .product();
        let living = self
            .stats
            .get(crate::stats::S::LivingBottom as usize)
            .copied()
            .unwrap_or(1.0);
        // Richer societies can spare more people for thinking.
        let spare = (living as f64 / 2.0).clamp(0.4, 12.0).sqrt();
        let funded = 1.0 + 45.0 * self.flows.research + 4.0 * self.p(P::SpaceProgram);
        let free = 0.75 + 0.35 * self.gov.voice();
        1.0 * (people / 1e6).powf(self.guess.of(G::Minds))
            * spare
            * (0.25 + literacy)
            * science
            * funded
            * free
            * (0.8 + 0.4 * openness)
            * (1.0 + 1.5 * self.ai_mind)
            * (1.0 + self.guess.of(G::Rivalry) * self.spur)
    }

    /// Advances technology. `known_by` is the share of contacted nations that have each tech.
    pub fn research(
        &mut self,
        people: f64,
        literacy: f64,
        culture: &Culture,
        known_by: &dyn Fn(usize) -> f64,
        dt: f64,
    ) {
        self.progress += self.research_rate(people, literacy, culture.openness) * dt;
        for _ in 0..4 {
            let pick = match self.researching {
                Some(t) if !has(self.tech, ALL[t as usize]) => t,
                _ => match self.choose_tech(known_by) {
                    Some(t) => t,
                    None => {
                        // Ideas get harder to find.
                        let cost = FRONTIER_COST * 1.17f64.powf(self.frontier);
                        if self.progress >= cost {
                            self.progress -= cost;
                            self.frontier += 1.0;
                            continue;
                        }
                        break;
                    }
                },
            };
            self.researching = Some(pick);
            let cost = price(pick as usize, known_by);
            if self.progress < cost {
                break;
            }
            self.progress -= cost;
            self.tech |= 1 << pick;
            self.researching = None;
            // Refinements between breakthroughs add a little general progress.
            self.frontier += if TECHS[pick as usize].era >= 4 {
                0.35
            } else {
                0.0
            };
            self.log.push((
                EventKind::Tech,
                format!("discovered {}", TECHS[pick as usize].name),
            ));
        }
    }

    fn choose_tech(&mut self, known_by: &dyn Fn(usize) -> f64) -> Option<u8> {
        let rng: &mut Rng = &mut self.rng;
        let tech = self.tech;
        ALL.iter()
            .filter(|&&t| available(tech, t))
            .map(|&t| {
                let i = t as usize;
                let cost = price(i, known_by);
                (cost * rng.range(0.6, 1.4), i as u8)
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|x| x.1)
    }
}

/// Ideas that a technology takes, less when others already have it. The industrial and modern ones
/// took richer countries about 80 years each.
fn price(tech: usize, known_by: &dyn Fn(usize) -> f64) -> f64 {
    let hard = match TECHS[tech].era {
        4 => 2.1,
        5 => 2.4,
        _ => 1.0,
    };
    TECHS[tech].cost * hard * (1.0 - 0.85 * known_by(tech))
}
