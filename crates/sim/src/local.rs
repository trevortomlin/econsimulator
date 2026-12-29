//! America today: eight groups of states, and the rules that cities, states and Washington set.
//!
//! Every rule is measured against its level in 2025 ([`now`]), so the start itself is neutral and
//! only changes have effects. Sources and ranges are in `docs/research`.

use crate::america::{states, Cohorts, Health, Partners, Politics, States};
use crate::policy::P;
use crate::rng::Rng;
use crate::rules::{Ch, NCH};
use crate::types::good::*;
use crate::types::*;
use serde::{Deserialize, Serialize};

pub const FIRST_YEAR: f64 = 2025.0;
pub const NA: usize = 8;

/// Rules and programs as they stood in 2025.
pub const NOW: &[(P, f64)] = &[
    (P::Zoning, 0.35),
    (P::PermitTime, 0.6),
    (P::RentControl, 0.03),
    (P::PropertyTax, 0.010),
    (P::SolarBans, 0.15),
    (P::Preemption, 0.15),
    (P::NuclearBan, 0.176),
    (P::Licensing, 0.216),
    (P::NonCompetes, 0.7),
    (P::CleanStandard, 0.3),
    (P::Childcare, 0.004),
    (P::NuclearRules, 0.7),
    (P::Review, 2.2),
    (P::MortgageHelp, 1.0),
    (P::Pensions, 0.283),
    (P::ElderCare, 0.223),
    (P::PensionCut, 0.0),
    (P::Migrants, 0.001),
    (P::Research, 0.007),
];

pub fn now(p: P) -> f64 {
    NOW.iter().find(|x| x.0 == p).map_or(0.0, |x| x.1)
}

/// Facts about one group of states, from `data/us_regions.csv`.
pub struct Place {
    pub name: &'static str,
    /// Share of the US population.
    people: f64,
    /// GDP per person next to the US mean.
    rich: f64,
    /// Median house price in years of median income.
    price: f64,
    /// Yearly population growth from people moving within the country and births, less the US mean.
    drift: f64,
    /// Share of the group under a ban on new nuclear plants.
    ban: f64,
    /// Yearly disaster losses as a share of local GDP.
    hazard: f64,
}

/// West to east.
pub const PLACES: [Place; NA] = [
    place("California", 0.115, 1.24, 8.94, -0.0068, 1.0, 0.00076),
    place(
        "Pacific Northwest",
        0.036,
        1.12,
        6.66,
        -0.0008,
        0.347,
        0.00156,
    ),
    place("Mountain West", 0.078, 0.94, 6.21, 0.0040, 0.0, 0.00156),
    place("Plains", 0.042, 0.92, 4.03, -0.0008, 0.0, 0.00156),
    place("Texas", 0.094, 1.05, 4.51, 0.0093, 0.0, 0.00308),
    place("Midwest", 0.176, 0.94, 4.02, -0.0039, 0.098, 0.00156),
    place("Southeast", 0.267, 0.86, 5.29, 0.0040, 0.0, 0.00364),
    place("Northeast", 0.192, 1.15, 5.74, -0.0043, 0.158, 0.00156),
];

const fn place(
    name: &'static str,
    people: f64,
    rich: f64,
    price: f64,
    drift: f64,
    ban: f64,
    hazard: f64,
) -> Place {
    Place {
        name,
        people,
        rich,
        price,
        drift,
        ban,
        hazard,
    }
}

/// How strict building rules are, 0 to 1. Judged from prices, since few places publish an index.
fn strict(a: usize) -> f64 {
    ((PLACES[a].price - 3.5) / 5.5).clamp(0.05, 1.0)
}

/// Kind, size and years of a shock.
type Hit = (ShockKind, f64, f64);

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct Area {
    /// Homes, 2025 = 1.
    pub homes: f64,
    /// Homes started per existing home per year.
    pub building: f64,
    /// Real rent, 2025 = 1.
    pub rent: f64,
    /// Real house price, 2025 = 1.
    pub price: f64,
    /// Population, 2025 = 1.
    pub people: f64,
    /// Real income per person, 2025 = 1.
    pub income: f64,
    first_people: f64,
    first_income: f64,
}

/// Electricity, in TWh a year.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Power {
    pub demand: f64,
    pub data_centers: f64,
    pub nuclear: f64,
    pub clean: f64,
    pub hydro: f64,
    pub gas: f64,
    pub coal: f64,
    /// Nuclear output under construction, by how far along it is.
    pub pipeline: [f64; 4],
    /// Nuclear output finished since 2025, which drives learning.
    pub nuclear_built: f64,
    /// Average real price, 2025 = 1.
    pub price: f64,
    /// Full cost of a new nuclear plant, dollars per MWh.
    pub nuclear_cost: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Local {
    /// State group of each region of the map, by region id.
    pub area_of: Vec<u8>,
    pub areas: [Area; NA],
    pub power: Power,
    first_gdp: f64,
    /// Share of people over 65.
    pub old: f64,
    /// Average interest on all public debt, which trails the market.
    pub debt_rate: f64,
    /// Social Security retirement fund, as a share of GDP.
    pub fund: f64,
    pub fund_empty: Option<f64>,
    /// Payroll tax beyond the rates of 2025 that the fund has yet to book.
    pub paid_in: f64,
    /// How far new pensions have fallen behind wages.
    pub behind: f64,
    /// Extra public research since 2025 that already bears fruit, in years of GDP.
    ideas: f64,
    /// Research on its way to use, by stage.
    lag: [f64; 4],
    /// Log change in productivity from rules, research and age.
    pub overall: f64,
    /// Points of income tax added as pay outgrows the tax brackets.
    pub creep: f64,
    /// Homes missing, as a share of all homes.
    pub shortage: f64,
    pub rent: f64,
    pub price: f64,
    pub building: f64,
    /// Real house prices next to incomes, which credit pulls toward.
    pub anchor: f64,
    pub air_deaths: f64,
    /// Chance events of its own, so that runs with different rules meet the same luck.
    dice: Rng,
    /// Luck with AI, drawn apart so that it does not disturb the rest.
    ai_dice: Rng,
    /// Chance of a large AI accident per year.
    pub ai_odds: f64,
    pub states: States,
    pub politics: Politics,
    pub cohorts: Cohorts,
    pub health: Health,
    pub partners: Partners,
    /// What these add to the effects of the rules, by channel.
    pub push: Vec<f64>,
}

/// National averages over the groups of states, by people.
fn average(areas: &[Area; NA], f: impl Fn(&Area) -> f64) -> f64 {
    let all: f64 = (0..NA).map(|a| PLACES[a].people * areas[a].people).sum();
    (0..NA)
        .map(|a| PLACES[a].people * areas[a].people * f(&areas[a]))
        .sum::<f64>()
        / all
}

impl Local {
    /// Assigns regions to groups of states from west to east and sets their population.
    pub fn new(regs: &mut [&mut Region], width: usize, count: usize, seed: u64) -> Local {
        let mut order: Vec<usize> = (0..regs.len()).collect();
        order.sort_by_key(|&i| (regs[i].city as usize % width, regs[i].id));
        let mut area_of = vec![0u8; count];
        let n = order.len();
        let mut at = 0;
        for a in 0..NA {
            // Every group gets a region while there are enough of them.
            let spare = n.saturating_sub(NA) as f64;
            let before: f64 = PLACES[..=a].iter().map(|p| p.people).sum();
            let to = ((a + 1) + (before * spare).round() as usize).min(n);
            let part: Vec<usize> = order[at.min(n)..to].to_vec();
            at = to;
            for i in part {
                area_of[regs[i].id as usize] = a as u8;
            }
        }
        let total: f64 = regs.iter().map(|r| r.people()).sum();
        for a in 0..NA {
            let here: f64 = regs
                .iter()
                .filter(|r| area_of[r.id as usize] == a as u8)
                .map(|r| r.people())
                .sum();
            for r in regs
                .iter_mut()
                .filter(|r| area_of[r.id as usize] == a as u8)
            {
                let k = PLACES[a].people * total / here.max(1.0);
                r.pop.iter_mut().for_each(|q| q.n *= k);
                r.land *= k;
            }
        }
        let area = Area {
            homes: 1.0,
            building: 0.0099,
            rent: 1.0,
            price: 1.0,
            people: 1.0,
            income: 1.0,
            first_people: 0.0,
            first_income: 0.0,
        };
        Local {
            area_of,
            areas: [area; NA],
            power: Power {
                demand: 4430.0,
                data_centers: 230.0,
                nuclear: 785.0,
                clean: 837.0,
                hydro: 315.0,
                gas: 1771.0,
                coal: 722.0,
                pipeline: [0.0; 4],
                nuclear_built: 0.0,
                price: 1.0,
                nuclear_cost: 160.0,
            },
            first_gdp: 0.0,
            old: 0.184,
            debt_rate: 0.033,
            fund: 0.084,
            fund_empty: None,
            paid_in: 0.0,
            behind: 0.0,
            ideas: 0.0,
            lag: [0.0; 4],
            overall: 0.0,
            creep: 0.0,
            shortage: 0.026,
            rent: 1.0,
            price: 1.0,
            building: 0.0099,
            anchor: 1.0,
            air_deaths: 0.0,
            dice: Rng::new(seed ^ 0x5eed),
            ai_dice: Rng::new(seed ^ 0xa1),
            ai_odds: 0.0,
            states: States::default(),
            politics: Politics::new(seed),
            cohorts: Cohorts::default(),
            health: Health::default(),
            partners: Partners::default(),
            push: vec![0.0; NCH],
        }
    }

    pub fn name(a: usize) -> &'static str {
        PLACES[a].name
    }

    /// Output per worker of a region next to the national mean.
    pub fn rich(&self, region: u16) -> f64 {
        // Capital follows skill, so the gap in productivity is smaller than the gap in output.
        PLACES[self.area_of[region as usize] as usize]
            .rich
            .powf(0.7)
    }

    pub fn push(&mut self, c: Ch, x: f64) {
        self.push[c as usize] += x;
    }

    /// Mean over the groups of states, by their share of the economy.
    pub fn mean(&self, f: impl Fn(usize) -> f64) -> f64 {
        let size = |a: usize| PLACES[a].people * PLACES[a].rich * self.areas[a].people;
        let all: f64 = (0..NA).map(size).sum();
        (0..NA).map(|a| size(a) * f(a)).sum::<f64>() / all
    }

    /// People next to 2025, averaged over the groups of states.
    pub fn average_people(&self) -> f64 {
        (0..NA)
            .map(|a| PLACES[a].people * self.areas[a].people)
            .sum()
    }

    /// Lowest legal wage of a region as a share of average pay, under the laws of its states.
    pub fn wage_floor(&self, region: u16, level: f64) -> f64 {
        let a = self.area_of[region as usize] as usize;
        states::wage_floor(a, PLACES[a].rich, level)
    }
}

impl Nation {
    /// Change of a rule since 2025.
    fn moved(&self, p: P) -> f64 {
        self.p(p) - now(p)
    }

    /// Share of the usual workforce that is left after aging and childcare.
    pub fn work_share(&self) -> f64 {
        let base = match &self.local {
            Some(l) => {
                let care = (self.moved(P::Childcare) / 0.006).clamp(-1.0, 1.5);
                l.cohorts.workers + 0.010 * care
            }
            None => 1.0,
        };
        // People work a little less when they keep less of their pay.
        let creep = self.local.as_ref().map_or(0.0, |l| l.creep);
        let kept = (1.0 - self.p(P::IncomeTax) - creep).max(0.05) / 0.8;
        let effort = kept.powf(0.24 * crate::economy::modernity(self.tech));
        base * effort * (1.0 + self.rules.on(Ch::Workers))
    }

    /// Gains and losses in productivity from rules, by sector.
    pub fn rule_gains(&self) -> [f64; NG] {
        let mut a: [f64; NG] = std::array::from_fn(|g| self.rules.gain(g));
        // Errors and fraud cost up to about 1% of what the office work done by AI is worth.
        let office = 0.5 * (self.automation[KNOW][2] + self.automation[KNOW][3]);
        let care = (0.01 * office * self.rules.on(Ch::AiCare)).exp();
        a.iter_mut().for_each(|x| *x *= care);
        let Some(l) = &self.local else {
            return a;
        };
        a.iter_mut().for_each(|x| *x *= l.overall.exp());
        // Licenses keep people out of trades and raise prices there.
        a[SERVICE] *= 1.0 - 0.05 * self.moved(P::Licensing);
        a[KNOW] *= 1.0 - 0.05 * self.moved(P::Licensing);
        a[ENERGY] *= l.power.price.max(0.2).powf(-0.35);
        a
    }

    /// Pension for each person over 65, as a share of GDP per head.
    pub fn pension(&self) -> f64 {
        let Some(l) = &self.local else { return 0.0 };
        let cut = if l.fund_empty.is_some() {
            0.25 * self.p(P::PensionCut)
        } else {
            0.0
        };
        self.full_pension(l.behind) * (1.0 - cut)
    }

    /// Pension before any cut for an empty fund.
    fn full_pension(&self, behind: f64) -> f64 {
        let later = 1.0 - 0.065 * self.rules.felt(P::RetirementAge);
        self.p(P::Pensions) * later.max(0.0) * (-behind).exp()
    }

    /// Public health care for people over 65, as a share of GDP.
    pub fn elder_care(&self, year: f64) -> f64 {
        let Some(l) = &self.local else { return 0.0 };
        // Costs per patient outrun incomes.
        let costly = 1.007f64.powf((year - FIRST_YEAR).clamp(0.0, 40.0));
        self.p(P::ElderCare) * l.old * costly
    }

    /// Records where the country stands when the projection begins.
    pub fn start_local(&mut self, regs: &[Region]) {
        let gdp = self.flows.real_gdp;
        let price_index = self.price_index;
        let Some(l) = &mut self.local else { return };
        l.first_gdp = gdp;
        for a in 0..NA {
            let (n, y) = sums(regs, &l.area_of, a);
            l.areas[a].first_people = n;
            l.areas[a].first_income = y / n.max(1.0) / price_index;
        }
        self.clean = 0.5 * l.power.clean / l.power.demand;
    }

    /// Housing, power, population, research and chance events of one step.
    pub fn run_local(
        &mut self,
        regs: &mut [Region],
        ai: &AiParams,
        future: &crate::future::FutureParams,
        clean_cost: f64,
        year: f64,
        dt: f64,
    ) {
        let Some(mut l) = self.local.take() else {
            return;
        };
        l.push.iter_mut().for_each(|x| *x = 0.0);
        self.run_people(&mut l, regs, year, dt);
        let labor: f64 = regs.iter().flat_map(|r| r.labor).sum::<f64>().max(1.0);
        let people: f64 = regs.iter().map(Region::people).sum::<f64>().max(1.0);
        let jobless = self.flows.jobless / labor;
        self.run_states(&mut l, jobless, dt);
        self.run_health(&mut l, jobless, year, dt);
        self.run_groups(&mut l, regs, jobless, dt);
        self.run_partners(&mut l, dt);
        self.run_politics(&mut l, people, jobless, year, dt);
        self.run_housing(&mut l, regs, dt);
        self.run_power(&mut l, ai, (clean_cost, future.reactor), year, dt);
        self.run_rules(&mut l, year, dt);
        self.run_luck(&mut l, (future.risk, future.taiwan), year, dt);
        self.run_ai_risk(&mut l, future.risk, dt);
        self.local = Some(l);
    }

    fn run_people(&mut self, l: &mut Local, regs: &mut [Region], year: f64, dt: f64) {
        let total: f64 = regs.iter().map(Region::people).sum::<f64>().max(1.0);
        // Cash for parents lifts births a little. High rents hold them down.
        let cash = 0.8 * (self.p(P::Childcare) - now(P::Childcare)) / 0.01;
        let more = 1.0 + 0.01 * cash - 0.05 * l.rent.max(0.1).ln() + self.rules.on(Ch::Births);
        let come = self.p(P::Migrants) - self.rules.felt(P::Deportations);
        let sick = self.rule_deaths() + 0.02 * self.shock(ShockKind::Pandemic);
        let (births, deaths) = l
            .cohorts
            .live(more.max(0.2), sick, self.long_life, come, dt);
        let grow = births - deaths;
        // People follow pay and flee rents. What drove moves in 2025 fades over two decades.
        let fade = (-(year - FIRST_YEAR).max(0.0) / 20.0).exp();
        let truce = self.p(P::TaxTruce);
        let pull = |a: usize| {
            let x = &l.areas[a];
            0.02 * (x.income / x.rent.powf(0.33)).max(0.05).ln()
        };
        let mean: f64 = (0..NA)
            .map(|a| PLACES[a].people * l.areas[a].people * pull(a))
            .sum::<f64>()
            / (0..NA)
                .map(|a| PLACES[a].people * l.areas[a].people)
                .sum::<f64>();
        let rate: Vec<f64> = regs
            .iter()
            .map(|r| {
                let a = l.area_of[r.id as usize] as usize;
                PLACES[a].drift * fade
                    + (pull(a) - mean).clamp(-0.02, 0.02)
                    + l.states.push(a, truce)
            })
            .collect();
        for c in 0..NC {
            let mut moving = Pop::default();
            let gain: f64 = regs
                .iter()
                .zip(&rate)
                .map(|(r, x)| r.pop[c].n * x.max(0.0))
                .sum();
            let loss: f64 = regs
                .iter()
                .zip(&rate)
                .map(|(r, x)| r.pop[c].n * (-x).max(0.0))
                .sum();
            let size = 0.5 * (gain + loss);
            if gain > 0.0 && loss > 0.0 {
                for (r, x) in regs.iter_mut().zip(&rate) {
                    if *x < 0.0 {
                        let q = &mut r.pop[c];
                        let part = (-x * size / loss * dt).min(0.2);
                        for (from, to) in [
                            (&mut q.n, &mut moving.n),
                            (&mut q.equity, &mut moving.equity),
                            (&mut q.income, &mut moving.income),
                        ] {
                            *to += *from * part;
                            *from -= *from * part;
                        }
                        let cash = q.money.max(0.0) * part;
                        q.money -= cash;
                        moving.money += cash;
                    }
                }
                let weights: Vec<f64> = regs
                    .iter()
                    .zip(&rate)
                    .map(|(r, x)| r.pop[c].n * x.max(0.0) / gain)
                    .collect();
                for (r, k) in regs.iter_mut().zip(weights) {
                    let q = &mut r.pop[c];
                    q.n += moving.n * k;
                    q.money += moving.money * k;
                    q.equity += moving.equity * k;
                    q.income += moving.income * k;
                }
            }
        }
        // A larger skilled share brings more professionals and fewer laborers.
        let skill = 0.5 * self.rules.felt(P::SkilledVisas);
        let mix = [0.45 - skill, 0.20, 0.10, 0.22 + skill, 0.03];
        for r in regs.iter_mut() {
            let n = r.people();
            for c in 0..NC {
                let q = &mut r.pop[c];
                q.n = (q.n * (grow * dt).exp() + come * n * mix[c] * dt).max(0.0);
            }
        }
        let after: f64 = regs.iter().map(Region::people).sum::<f64>().max(1.0);
        l.old = l.cohorts.old().min(0.6);
        let e = ease(1.0, dt);
        self.flows.births += (births - self.flows.births) * e;
        self.flows.deaths += (deaths - self.flows.deaths) * e;
        debug_assert!(after > 0.2 * total);
    }

    fn run_housing(&mut self, l: &mut Local, regs: &[Region], dt: f64) {
        // Loans for homes follow lasting changes in rates, not every meeting of the Fed.
        let real = (l.debt_rate - 0.02).clamp(0.0, 0.1);
        let credit = ((0.045 + 0.013) / (0.045 + real)).powf(0.5);
        let help = 1.0 + 0.042 * self.moved(P::MortgageHelp);
        let tax = ((0.07 + now(P::PropertyTax)) / (0.07 + self.p(P::PropertyTax))).powf(0.7);
        let free = |pre: f64| 1.0 - 0.7 * pre;
        let zoning = self.p(P::Zoning) / now(P::Zoning) * free(self.p(P::Preemption))
            / free(now(P::Preemption));
        let wait = self.moved(P::PermitTime);
        let capped = self.moved(P::RentControl);
        let mood = self.mood.clamp(0.2, 1.2).powi(2);
        let supply = 1.0 - 0.035 * capped;
        let on = |c: Ch| self.rules.times(c);
        let (rents, demand, extra_cost) = (on(Ch::Rent), on(Ch::HomeDemand), on(Ch::HomeCost));
        let public = self.rules.on(Ch::HomeSupply);
        for a in 0..NA {
            let (n, y) = sums(regs, &l.area_of, a);
            let x = &mut l.areas[a];
            if x.first_people <= 0.0 {
                continue;
            }
            x.people = n / x.first_people;
            let income = y / n.max(1.0) / self.price_index / x.first_income.max(1e-9);
            x.income += (income - x.income) * ease(0.5, dt);
            let z0 = strict(a);
            let z = (z0 * zoning).clamp(0.0, 1.3);
            // Richer people want more and larger homes, but far less than in step with income.
            let need = x.people * x.income.max(0.1).powf(0.4);
            let rent = (need / (x.homes * supply)).powf(1.0 / 0.65) * (1.0 + 0.03 * capped) * rents;
            x.rent += (rent - x.rent) * ease(0.7, dt);
            let price = x.rent * credit * help * tax * demand;
            x.price += (price - x.price) * ease(0.7, dt);
            // Rules add cost, take time and cap how much may be built.
            let cost = (1.0 + 0.5 * z) / (1.0 + 0.5 * z0) * (1.0 + 0.046 * wait) * extra_cost;
            let answer = 3.0 + (0.6 - 3.0) * z;
            let goal = 0.0099
                * (x.price / cost).max(0.05).powf(answer)
                * (1.0 + 0.6 * (z0 - z))
                * (1.0 - 0.3 * capped)
                * mood;
            x.building += (goal.clamp(0.001, 0.03) - x.building)
                * ease(1.0 / (1.0 + self.p(P::PermitTime)), dt);
            x.homes *= ((x.building + public - 0.003) * dt).exp();
        }
        l.rent = average(&l.areas, |x| x.rent);
        l.price = average(&l.areas, |x| x.price);
        l.building = average(&l.areas, |x| x.building);
        let income = average(&l.areas, |x| x.income);
        l.anchor = (l.price / income.max(0.1).powf(0.6)).clamp(0.3, 3.0);
        l.shortage = 0.026 + 0.65 * l.rent.ln();
    }

    fn run_power(
        &mut self,
        l: &mut Local,
        ai: &AiParams,
        (clean_cost, reactor): (f64, f64),
        year: f64,
        dt: f64,
    ) {
        let gdp = (self.flows.real_gdp / l.first_gdp.max(1e-9)).max(0.1);
        let usual = 1.018f64.powf(year - FIRST_YEAR);
        let p = &mut l.power;
        let most = 900.0
            * ai.energy_use.powf(0.7)
            * (0.4 + ai.mind_speed)
            * self.rules.times(Ch::DataCenters);
        p.data_centers += 0.27 * p.data_centers * (1.0 - p.data_centers / most.max(115.0)) * dt;
        let other = 4200.0
            * 1.005f64.powf(year - FIRST_YEAR)
            * (gdp / usual).powf(0.5)
            * p.price.max(0.2).powf(-0.25)
            * self.rules.times(Ch::PowerNeed);
        let demand = other + p.data_centers;

        let review = self.p(P::Review);
        let help = 2000.0 * (self.p(P::GreenSubsidy) - 0.001);
        let carbon = 45.0 * self.p(P::CarbonTax);
        // Nuclear: rules set the level of cost, delay adds interest, steady orders bring learning.
        let years = 3.5 + 3.6 * self.p(P::NuclearRules) + 0.45 * review;
        let rate = (l.debt_rate + 0.035).clamp(0.03, 0.15);
        let learned = (1.0 + p.nuclear_built / 35.0).powf(-0.20).max(0.45);
        let build = reactor * (0.65 + 0.5 * self.p(P::NuclearRules)) * learned;
        p.nuclear_cost = build * (1.0 + 0.5 * rate * years) * (rate + 0.012) / 8.06 + 30.0 - help
            + self.rules.on(Ch::NuclearCost);
        p.nuclear_cost = p.nuclear_cost.max(20.0);
        let share = p.clean / demand;
        // Sun and wind need more storage and wires as their share grows.
        let clean = 45.0 * (clean_cost / 0.55).clamp(0.4, 1.5) * (1.0 + 1.1 * share)
            + 3.0 * (review - now(P::Review))
            - help
            + self.rules.on(Ch::CleanCost);
        let gas = 62.0 * (1.0 + 0.5 * self.shock(ShockKind::Energy))
            + carbon
            + self.rules.on(Ch::GasCost);

        let banned: f64 = (0..NA).map(|a| PLACES[a].people * PLACES[a].ban).sum();
        let open = 1.0 - (banned * self.p(P::NuclearBan) / now(P::NuclearBan)).clamp(0.0, 1.0);
        let sites = (1.0 - self.p(P::SolarBans)) / (1.0 - now(P::SolarBans));
        // Lines and grid hookups take longer when reviews do.
        let grid = (3.2 / (1.0 + review)).min(2.0) * self.rules.times(Ch::GridSpeed);
        let push = 1.0 + 1.5 * self.moved(P::CleanStandard);
        let odds = |cost: f64| (-cost / 14.0).exp();
        let (wn, wc, wg) = (
            odds(p.nuclear_cost) * open,
            odds(clean) * sites * grid * push.max(0.1),
            odds(gas),
        );
        let all = (wn + wc + wg).max(1e-300);
        let coal_exit = 0.045 + 0.05 * self.p(P::CleanStandard) + 0.10 * self.p(P::CarbonTax);
        let coal_exit = (coal_exit + self.rules.on(Ch::CoalExit)).max(0.0);
        let retire = p.coal * coal_exit + p.gas * 0.02 + p.clean * 0.025 + p.nuclear * 0.006;
        let made = p.nuclear + p.clean + p.hydro + p.gas + p.coal;
        let need = (retire + (demand - made) * 1.0).max(0.0);
        let start = need * wn / all;
        let mut flow = start;
        for stage in &mut p.pipeline {
            let out = *stage * ease(4.0 / years, dt) / dt;
            *stage += (flow - out) * dt;
            flow = out;
        }
        p.nuclear += (flow - 0.006 * p.nuclear) * dt;
        p.nuclear_built += flow * dt;
        p.clean += (need * wc / all - 0.025 * p.clean) * dt;
        p.coal -= p.coal * coal_exit * dt;
        // Gas plants are quick to build, so they fill what is left.
        p.demand = demand;
        p.gas = (demand - p.nuclear - p.clean - p.hydro - p.coal).max(0.0);

        let built = p.nuclear_built.min(p.nuclear);
        let sum = p.nuclear + p.clean + p.hydro + p.gas + p.coal;
        let energy = ((p.nuclear - built) * 35.0
            + built * p.nuclear_cost
            + p.clean * (clean + help)
            + p.hydro * 25.0
            + p.gas * gas
            + p.coal * (45.0 + 2.0 * carbon))
            / sum;
        // Wires cost more when demand grows fast.
        let wires = 80.0 * (1.0 + 0.15 * (demand / 4430.0 - 1.0)) * (0.93 + 0.032 * review);
        let price = (energy + wires) / 130.0 * self.rules.times(Ch::PowerPrice);
        p.price += (price - p.price) * ease(0.5, dt);
        l.air_deaths = 24.6 * p.coal + 2.8 * p.gas + 0.03 * (p.nuclear + p.clean);
        self.clean = 0.5 * p.clean / p.demand;
    }

    fn run_rules(&mut self, l: &mut Local, year: f64, dt: f64) {
        // Public research pays off after about eight years, and old knowledge fades.
        let mut flow = self.p(P::Research) - now(P::Research);
        for stage in &mut l.lag {
            let out = *stage;
            *stage += (flow - *stage) * ease(0.5, dt);
            flow = out;
        }
        l.ideas += (flow - 0.08 * l.ideas) * dt;
        // Workforce loss is counted in `work_share`. This is the part that slows each worker.
        let age = -0.10 * (l.old / 0.184).ln();
        let goal = 1.4 * l.ideas + age
            - 0.012 * self.moved(P::NonCompetes)
            - 0.002 * (self.p(P::Review) - now(P::Review));
        l.overall += (goal - l.overall) * ease(0.3, dt);
        // Worth about 1.6% of GDP by 2056.
        l.creep = 0.0007 * (year - FIRST_YEAR).clamp(0.0, 31.0);

        let gdp = self.flows.gdp.max(1e-9);
        // Long bonds pay a little more than the Fed's rate, plus 2 basis points for each point of
        // debt above the level of 2025.
        let market = self.policy_rate
            + 0.006
            + 0.02 * (self.debt() / gdp - 0.99).clamp(-0.5, 5.0)
            + self.rules.on(Ch::BondRate);
        l.debt_rate += (market - l.debt_rate) * ease(0.17, dt);
        l.behind = (l.behind + 0.009 * self.p(P::PensionGrowth) * dt).min(0.5);
        // Payroll taxes bring in 4.55% of GDP for pensions under the rates of 2025.
        let extra = std::mem::take(&mut l.paid_in) / gdp;
        let surplus = (0.0455 - self.full_pension(l.behind) * l.old) * dt + extra;
        if l.fund_empty.is_some() && surplus > 0.0 {
            l.fund_empty = None;
        }
        if l.fund_empty.is_none() {
            l.fund += surplus - 0.012 * l.fund * dt;
            if l.fund <= 0.0 {
                l.fund = 0.0;
                l.fund_empty = Some(year);
                self.log.push((
                    EventKind::Finance,
                    "ran out of money in the Social Security fund".into(),
                ));
            }
        }
    }

    /// Draws recessions, crises and disasters. The number of draws never depends on policy.
    fn run_luck(&mut self, l: &mut Local, (scale, taiwan): (f64, f64), year: f64, dt: f64) {
        use ShockKind::*;
        let on = |c: Ch| self.rules.times(c);
        let (crisis, sick, chips) = (on(Ch::Crisis), on(Ch::Pandemic), on(Ch::ChipSafety));
        let events: [(f64, &str, &[Hit]); 6] = [
            (0.13, "a recession", &[(Confidence, 0.16, 1.4)]),
            (
                0.02 * crisis,
                "a financial crisis",
                &[
                    (BankLosses, 0.06, 1.5),
                    (Confidence, 0.3, 2.0),
                    (Housing, 0.05, 2.0),
                ],
            ),
            (0.02, "a pandemic", &[(Pandemic, 0.14 * sick, 1.3)]),
            (0.09, "an oil shock", &[(Energy, 0.3, 0.8)]),
            (0.02, "a large cyberattack", &[(Output, 0.02, 1.0)]),
            (
                taiwan / scale.max(1e-9),
                "a war over Taiwan",
                &[(Output, 0.055 * chips, 2.0), (Confidence, 0.2, 1.5)],
            ),
        ];
        for (odds, name, hits) in events {
            let (roll, force) = (l.dice.f(), 0.6 + 0.8 * l.dice.f());
            if roll < odds * scale * dt {
                for &(kind, size, years) in hits {
                    self.shocks.push(Shock {
                        kind,
                        size: size * force,
                        years,
                        age: 0.0,
                    });
                }
                self.log
                    .push((EventKind::Disaster, format!("was hit by {name}")));
            }
        }
        // Storms and fires destroy buildings and machines. Most years are mild, a few are not.
        let (which, size) = (l.dice.f(), l.dice.f());
        let all: f64 = PLACES.iter().map(|p| p.people * p.hazard).sum();
        let mut x = which * all;
        let mut a = 0;
        while a + 1 < NA && x > PLACES[a].people * PLACES[a].hazard {
            x -= PLACES[a].people * PLACES[a].hazard;
            a += 1;
        }
        let growth = 1.035f64.powf(year - FIRST_YEAR);
        let loss = 0.0048
            * self.rules.times(Ch::Disaster)
            * scale.min(1.0)
            * growth
            * size.powi(5)
            * 6.0
            * dt
            * self.flows.gdp;
        let value: f64 = self
            .firms
            .iter()
            .filter(|f| l.area_of[f.region as usize] == a as u8)
            .map(|f| f.capital)
            .sum::<f64>()
            * self.price[MACHINE];
        let homes = 1.5 * self.flows.gdp * PLACES[a].people;
        let part = (loss / (value + homes).max(1e-9)).min(0.3);
        for f in &mut self.firms {
            if l.area_of[f.region as usize] == a as u8 {
                f.capital *= 1.0 - part;
            }
        }
        l.areas[a].homes *= 1.0 - part;
    }
}

impl Nation {
    /// Accidents and abuse get likelier as AI does more of the work. Nobody knows the true odds:
    /// one in a hundred a year with half of office work automated is a guess.
    fn run_ai_risk(&mut self, l: &mut Local, scale: f64, dt: f64) {
        let (roll, force) = (l.ai_dice.f(), 0.5 + l.ai_dice.f());
        let done = 0.5 * (self.automation[KNOW][2] + self.automation[KNOW][3]);
        let odds = 0.02 * done * self.rules.times(Ch::AiRisk);
        l.ai_odds = odds;
        if roll < odds * scale * dt {
            for (kind, size, years) in [
                (ShockKind::Output, 0.02, 1.0),
                (ShockKind::Confidence, 0.15, 1.2),
            ] {
                self.shocks.push(Shock {
                    kind,
                    size: size * force,
                    years,
                    age: 0.0,
                });
            }
            self.log
                .push((EventKind::Disaster, "was hit by a large AI accident".into()));
        }
    }
}

fn sums(regs: &[Region], area_of: &[u8], a: usize) -> (f64, f64) {
    regs.iter()
        .filter(|r| area_of[r.id as usize] == a as u8)
        .fold((0.0, 0.0), |(n, y), r| {
            (
                n + r.people(),
                y + r.pop.iter().map(|q| q.income).sum::<f64>(),
            )
        })
}
