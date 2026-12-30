//! Credit, confidence and shocks: household loans, house prices, bank runs and the disturbances
//! that set off crises.

use crate::economy::modernity;
use crate::guess::G;
use crate::policy::P;
use crate::rules::Ch;
use crate::types::*;

/// Fall in confidence and lending for each unit of loans that banks lose. Even rescued banks lend
/// less for a while.
const BANK_FEAR: f64 = 5.0;
/// Value of homes in years of GDP when prices are normal.
const HOME_VALUE: f64 = 1.8;
/// Household debt that lenders and families are comfortable with, as a share of home value.
const NORMAL_LTV: f64 = 0.75;
/// How household debt splits between classes, per unit of income.
const BORROWS: [f64; NC] = [0.6, 0.9, 1.1, 1.3, 0.5];

impl Nation {
    /// Share of the money for wants beyond food and heat that modern households put aside, because
    /// borrowing is dear, jobs are at risk or a banking crisis is still fresh.
    pub fn caution(&self) -> f64 {
        let dear = (self.felt_rate - 0.025).clamp(-0.02, 0.12);
        let fear = (1.0 - self.mood).max(0.0);
        let x = self.guess.of(G::Dear) * dear
            + self.guess.of(G::Wary) * self.wary
            + self.guess.of(G::Fear) * fear;
        modernity(self.tech) * x.clamp(0.0, 0.3)
    }

    /// Present strength of one kind of shock, summed over all in force.
    pub fn shock(&self, kind: ShockKind) -> f64 {
        self.shocks
            .iter()
            .filter(|s| s.kind == kind)
            .map(|s| s.size * (1.0 - s.age / s.years.max(1e-6)).clamp(0.0, 1.0))
            .sum()
    }

    /// How far a central bank can steer interest rates and supply banks with cash. Gold ties its
    /// hands, because it must defend its reserves.
    pub fn rate_grip(&self) -> f64 {
        let bank = self.p(P::CentralBank);
        if self.fiat() {
            bank
        } else {
            bank * (1.0 - 0.75 * self.p(P::GoldStandard))
        }
    }

    /// Share of normal new lending that reserves allow. Without a central bank to lend them more,
    /// banks stop at about eight times the metal or paper money there is.
    pub fn reserve_room(&self, lent: f64) -> f64 {
        let limit = 8.0 * self.base_money.max(0.0) / (1.0 - self.rate_grip()).max(0.02);
        let room = (2.0 - 2.0 * lent / limit.max(1e-9)).clamp(0.0, 1.0);
        // A central bank that prints its own money lends banks the reserves they ask for.
        if self.fiat() {
            room.max(self.rate_grip())
        } else {
            room
        }
    }

    /// Spreads a loan loss over banks by size. Without banks, savers take it.
    pub fn charge_banks(&mut self, loss: f64) {
        let total: f64 = self.banks.iter().map(|b| b.equity.max(0.0) + 1e-9).sum();
        if self.banks.is_empty() {
            self.pool -= loss;
            return;
        }
        for b in &mut self.banks {
            b.equity -= loss * (b.equity.max(0.0) + 1e-9) / total;
        }
    }

    /// How exposed the banks are to runs: panic that nobody guarantees against.
    pub fn run_risk(&self) -> f64 {
        let cover =
            1.0 - (1.0 - self.p(P::DepositInsurance)) * (1.0 - 0.7 * self.p(P::CentralBank));
        self.panic * (1.0 - cover)
    }

    /// Extra cash people want to hold, as a multiple of normal, when confidence is low.
    pub fn hoarding(&self) -> f64 {
        let m = modernity(self.tech);
        1.0 + self.guess.of(G::Hoard) * m * (1.0 - self.mood).max(0.0) + 1.0 * m * self.run_risk()
    }

    /// Updates confidence and ages shocks. Runs before spending is decided.
    pub fn run_mood(&mut self, regs: &[Region], dt: f64) {
        let labor: f64 = regs.iter().flat_map(|r| r.labor).sum::<f64>().max(1.0);
        let jobless = self.flows.jobless / labor;
        let worse = jobless - self.usual_jobless;
        self.usual_jobless += (jobless - self.usual_jobless) * ease(0.12, dt);
        let goal = 1.0
            - 0.7 * self.panic
            - self.guess.of(G::JobFear) * worse.clamp(-0.06, 0.25)
            - 1.6 * self.shock(ShockKind::Confidence)
            - 0.5 * self.shock(ShockKind::Pandemic)
            - BANK_FEAR * self.shock(ShockKind::BankLosses)
            + 0.6 * self.house_trend.clamp(-0.15, 0.1)
            + self.nerves
            + 0.3 * self.hype;
        self.mood += (goal.clamp(0.1, 1.2) - self.mood) * ease(1.5, dt);
        let real = (self.policy_rate - self.inflation).clamp(-0.05, 0.15);
        self.felt_rate += (real - self.felt_rate) * ease(1.0, dt);
        let crisis = (10.0 * self.shock(ShockKind::BankLosses))
            .max(self.panic)
            .min(1.0);
        let speed = if crisis > self.wary {
            1.5
        } else {
            self.guess.of(G::Forget)
        };
        self.wary += (crisis - self.wary) * ease(speed, dt);
        for s in &mut self.shocks {
            s.age += dt;
        }
        self.shocks.retain(|s| s.age < s.years);
    }

    /// Household borrowing, interest, defaults and house prices.
    pub fn run_homes(&mut self, regs: &mut [Region], loan_rate: f64, dt: f64) {
        let m = modernity(self.tech);
        let gdp = self.flows.gdp.max(1e-6);
        let debt: f64 = self.home_debt.iter().sum();
        if (self.banks.is_empty() || m < 0.05) && debt <= 0.0 {
            return;
        }
        // Deep household lending is a feature of rich, modern economies.
        let homes = HOME_VALUE * gdp * m * m;
        let labor: f64 = regs.iter().flat_map(|r| r.labor).sum::<f64>().max(1.0);
        let jobless = self.flows.jobless / labor;

        // Lenders loosen when prices rise and confidence is high. Rules hold them back.
        let rules = self.p(P::Regulation);
        let boom = 1.0 + 0.5 * self.house_trend.clamp(-0.1, 0.1) * (1.0 - 0.6 * rules);
        let real_rate = (loan_rate - self.inflation).clamp(-0.02, 0.2);
        let price_of_credit = (1.0 - 7.0 * (real_rate - 0.03)).clamp(0.35, 1.3);
        let goal = homes
            * self.house_price
            * NORMAL_LTV
            * boom
            * price_of_credit
            * self.rules.times(Ch::Credit)
            * self.mood.clamp(0.3, 1.15)
            * (1.0 - 0.7 * self.panic);

        let rule = self.p(P::BankCapital).max(0.03);
        let equity: f64 = self.banks.iter().map(|b| b.equity.max(0.0)).sum();
        let lent: f64 = self.banks.iter().map(|b| b.loans).sum::<f64>() + debt;
        let room = (equity / rule - lent).max(0.0) * self.reserve_room(lent) * ease(1.0, dt);
        let flow = if goal > debt {
            ((goal - debt) * ease(0.06, dt)).min(room)
        } else {
            (goal - debt) * ease(0.14, dt)
        };

        let mut income = [0.0; NC];
        for r in regs.iter() {
            for c in 0..NC {
                income[c] += r.pop[c].income.max(0.0);
            }
        }
        let weight: f64 = (0..NC)
            .map(|c| income[c] * BORROWS[c])
            .sum::<f64>()
            .max(1e-9);
        let trouble = 0.005
            + 0.35 * (jobless - 0.06).max(0.0)
            + 0.5 * (debt / (homes * self.house_price).max(1e-9) - 0.75).max(0.0);
        let mut interest_paid = 0.0;
        let mut lost = 0.0;
        for c in 0..NC {
            let owed = self.home_debt[c].max(0.0);
            let bad = owed * (trouble * dt).min(1.0);
            self.home_debt[c] -= bad;
            lost += bad;
            let borrow = (flow * income[c] * BORROWS[c] / weight).max(bad - owed);
            let due = self.home_debt[c] * loan_rate * dt;
            let mut left = 0.0;
            for q in regs.iter_mut().map(|r| &mut r.pop[c]) {
                let part = q.income.max(0.0) / income[c].max(1e-9);
                let mut x = (borrow - due) * part;
                // Nobody pays more than they have. The rest is added to the loan.
                let most = -q.money.max(0.0) * 0.6;
                if x < most {
                    left += most - x;
                    x = most;
                }
                q.money += x;
            }
            if income[c] > 0.0 {
                self.home_debt[c] = self.home_debt[c] + borrow + left;
                interest_paid += due;
            }
        }
        // Lenders recover about 60% by selling the home, which the write-off already nets out.
        let cost = lost * 0.4;
        let recovered = lost - cost;
        self.charge_banks(cost - interest_paid);
        self.home_debt[NC - 1] += recovered;

        // Prices feed on credit and on their own momentum until they lose touch with incomes.
        let anchor = self.local.as_ref().map_or(1.0, |l| l.anchor);
        let high = (self.house_price.max(0.05) / anchor).ln();
        let pull = -0.10 * high - 0.35 * high.powi(3);
        // Borrowing that only keeps up with incomes does not move prices.
        let usual = debt / gdp * (0.02 + self.inflation).clamp(0.0, 0.2);
        let fuel = 1.2 * (flow / gdp / dt - usual).clamp(-0.08, 0.08);
        let gloom = -0.12 * (1.0 - self.mood).max(0.0);
        let speed =
            pull + fuel + gloom - 0.55 * self.house_trend - 0.8 * self.shock(ShockKind::Housing);
        self.house_trend = (self.house_trend + speed * dt).clamp(-0.35, 0.25);
        self.house_price = (self.house_price * (self.house_trend * dt).exp()).clamp(0.2, 5.0);

        // Loan losses from a shock arrive over its whole length.
        let hit: f64 = self
            .shocks
            .iter()
            .filter(|s| s.kind == ShockKind::BankLosses)
            .map(|s| s.size * (dt / s.years.max(dt)).min(1.0))
            .sum();
        if hit > 0.0 {
            let k = (1.4 * hit).min(0.5);
            let mut loss = 0.0;
            for d in &mut self.home_debt {
                loss += *d * k;
                *d *= 1.0 - k;
            }
            for f in &mut self.firms {
                let x = f.loan * k;
                f.loan -= x;
                loss += x;
                if let Some(b) = self.banks.get_mut(f.bank as usize) {
                    b.loans -= x;
                }
            }
            self.charge_banks(loss);
        }

        // Banks facing withdrawals call in loans, which destroys money.
        let run = self.run_risk();
        if run > 0.05 {
            let pull = ease(0.8 * run, dt);
            for f in &mut self.firms {
                let x = (f.loan * pull).min(f.cash.max(0.0) * 0.5);
                f.loan -= x;
                f.cash -= x;
                if let Some(b) = self.banks.get_mut(f.bank as usize) {
                    b.loans -= x;
                }
            }
        }
    }
}
