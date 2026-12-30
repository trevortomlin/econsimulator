//! Production, labor, markets, firms and banks for one nation.
//!
//! Money only moves between accounts, except where base money or bank credit changes on purpose.
//! `Nation::money` and `Nation::money_issued` must therefore always agree.

use crate::fast::{pow_all, pow_each};
use crate::guess::G;
use crate::policy::{Gov, P};
use crate::rules::Ch;
use crate::tech::{has, ALL, T, TECHS};
use crate::types::good::*;
use crate::types::*;

/// Workers per person.
pub const PARTICIPATION: f64 = 0.48;
/// Diminishing returns to farm labor on fixed land.
const LAND_SHARE: f64 = 0.35;
/// Compute needed to replace one worker for a year.
const TASK_COMPUTE: f64 = 0.35;
/// Ore, coal or oil richness used up per unit of output.
const DEPLETION: f64 = 1.0 / 1.2e9;

const ALPHA: [f64; NG] = [0.25, 0.18, 0.32, 0.42, 0.32, 0.27, 0.22, 0.18, 0.48];
const DEPRECIATION: [f64; NG] = [0.05, 0.06, 0.06, 0.05, 0.07, 0.07, 0.06, 0.10, 0.22];
const BASE_A: [f64; NG] = [2.7, 3.2, 2.0, 3.0, 1.8, 1.4, 1.6, 0.9, 2.0];
/// How fast prices react, per year. Food markets move fast, services are sticky.
const PRICE_SPEED: [f64; NG] = [4.0, 3.0, 3.0, 4.0, 1.6, 1.4, 1.0, 1.0, 2.0];
/// Yearly spoilage of unsold stock.
const SPOIL: [f64; NG] = [0.35, 0.08, 0.02, 0.10, 0.10, 0.06, 1e3, 1e3, 1e3];
/// Stock firms like to hold, in years of output. Zero for goods that cannot be stored.
const STOCK: [f64; NG] = [0.15, 0.10, 0.12, 0.06, 0.12, 0.12, 0.0, 0.0, 0.0];

/// Value share of each input in gross output, `[sector][input]`.
const INPUTS: [[f64; NG]; NG] = [
    [0.0, 0.0, 0.0, 0.05, 0.05, 0.0, 0.0, 0.02, 0.0],
    [0.0, 0.0, 0.0, 0.05, 0.03, 0.0, 0.0, 0.0, 0.0],
    [0.0, 0.05, 0.0, 0.15, 0.02, 0.0, 0.0, 0.03, 0.0],
    [0.0, 0.0, 0.05, 0.0, 0.03, 0.0, 0.0, 0.04, 0.0],
    [0.05, 0.08, 0.08, 0.07, 0.0, 0.0, 0.04, 0.05, 0.0],
    [0.0, 0.10, 0.18, 0.05, 0.0, 0.0, 0.04, 0.05, 0.0],
    [0.02, 0.0, 0.0, 0.04, 0.06, 0.0, 0.0, 0.05, 0.0],
    [0.0, 0.0, 0.0, 0.02, 0.03, 0.0, 0.06, 0.0, 0.0],
    [0.0, 0.0, 0.03, 0.25, 0.0, 0.10, 0.0, 0.08, 0.0],
];

/// Labor mix by occupation before and after modernization.
const MIX_OLD: [[f64; NW]; NG] = [
    [0.97, 0.03, 0.0, 0.0],
    [0.95, 0.05, 0.0, 0.0],
    [0.70, 0.30, 0.0, 0.0],
    [0.60, 0.38, 0.01, 0.01],
    [0.30, 0.68, 0.01, 0.01],
    [0.35, 0.63, 0.01, 0.01],
    [0.74, 0.18, 0.05, 0.03],
    [0.04, 0.10, 0.44, 0.42],
    [0.02, 0.18, 0.20, 0.60],
];
const MIX_NEW: [[f64; NW]; NG] = [
    [0.45, 0.33, 0.10, 0.12],
    [0.45, 0.35, 0.10, 0.10],
    [0.28, 0.45, 0.12, 0.15],
    [0.14, 0.44, 0.16, 0.26],
    [0.18, 0.44, 0.18, 0.20],
    [0.14, 0.44, 0.16, 0.26],
    [0.36, 0.26, 0.26, 0.12],
    [0.03, 0.07, 0.36, 0.54],
    [0.02, 0.18, 0.20, 0.60],
];

/// Shares of discretionary spending, before and after modernization.
const WANTS_OLD: [f64; NG] = [0.28, 0.10, 0.02, 0.0, 0.30, 0.08, 0.22, 0.0, 0.0];
const WANTS_NEW: [f64; NG] = [0.09, 0.02, 0.0, 0.07, 0.21, 0.10, 0.36, 0.13, 0.02];
const SAVING: [f64; NC] = [0.03, 0.06, 0.08, 0.13, 0.38];
/// Money people like to keep, in years of income.
const CASH: [f64; NC] = [0.12, 0.16, 0.2, 0.25, 0.5];

/// Results of production that the market phase needs.
#[derive(Default)]
pub struct Work {
    /// Region id to position in the nation's region slice.
    pub local: Vec<u16>,
    pub avail: [bool; NG],
    pub modern: f64,
    /// Sector productivity at the start of the step.
    pub raw: [f64; NG],
    pub surplus: Vec<[f64; NC]>,
    pub kept: Vec<[f64; NC]>,
    pub compute_need: f64,
    pub value_added: f64,
    pub sector_added: [f64; NG],
    pub wage_bill: f64,
    /// Harvest tax in kind, sold by the state on the food market.
    pub state_food: f64,
    pub idle: Vec<[f64; NW]>,
    pub idle_value: Vec<f64>,
    /// Yearly return on a small firm by region and sector: a factor, a base and its power.
    pub returns: Vec<[(f64, f64, f64); NG]>,
    pub tax_reach: f64,
    /// What households spent on homes and lasting goods.
    pub built: f64,
    pub firms: Totals,
    /// Share of each good in stock that was exported this step.
    pub shipped: [f64; NG],
}

/// Sums over all firms, collected while the firms are visited anyway.
#[derive(Clone, Copy, Default)]
pub struct Totals {
    pub stock: [f64; NG],
    /// Yearly output.
    pub output: [f64; NG],
    pub labor: [f64; NG],
    pub cash: f64,
}

pub fn unlocked(tech: u64, g: usize) -> bool {
    match g {
        METAL => has(tech, T::Bronze),
        ENERGY => has(tech, T::Steam),
        KNOW => has(tech, T::Writing),
        COMPUTE => has(tech, T::MachineLearning),
        _ => true,
    }
}

/// 0 for a stone age society, 1 for one with every modern tech.
pub fn modernity(tech: u64) -> f64 {
    crate::tech::modern_share(tech)
}

pub fn transport_tech(tech: u64) -> f64 {
    [
        (T::Wheel, 0.15),
        (T::Sailing, 0.15),
        (T::Engineering, 0.25),
        (T::Navigation, 0.3),
        (T::Railways, 1.5),
        (T::Combustion, 2.0),
        (T::Container, 3.0),
    ]
    .iter()
    .filter(|(t, _)| has(tech, *t))
    .map(|(_, b)| b)
    .sum()
}

fn mix(old: f64, new: f64, m: f64) -> f64 {
    old + (new - old) * m
}

/// Share of farmland worked by hired labor instead of peasant households.
fn enclosure(tech: u64, gov: Gov) -> f64 {
    let mut e: f64 = 0.08;
    for (t, b) in [
        (T::Currency, 0.05),
        (T::Plough, 0.05),
        (T::CropRotation, 0.22),
        (T::Factory, 0.15),
        (T::Fertilizer, 0.12),
        (T::Combustion, 0.17),
        (T::GreenRev, 0.10),
    ] {
        if has(tech, t) {
            e += b;
        }
    }
    if gov == Gov::Command {
        e = e.max(0.85);
    }
    e.min(0.96)
}

impl Nation {
    /// Sector productivity from technology.
    pub fn productivity(&self) -> [f64; NG] {
        let mut a = BASE_A;
        for &t in ALL {
            if has(self.tech, t) {
                for &(g, b) in TECHS[t as usize].boosts {
                    a[g] *= b;
                }
            }
        }
        let step = 1.06f64.powf(self.frontier);
        for (g, x) in a.iter_mut().enumerate() {
            *x *= match g {
                SERVICE => 1.025f64.powf(self.frontier),
                COMPUTE => 1.18f64.powf(self.frontier),
                _ => step,
            };
        }
        a[COMPUTE] *= 1.0 + 6.0 * self.ai_mind;
        a[KNOW] *= 1.0 + 0.6 * self.ai_mind;
        a[ENERGY] /= 1.0 + self.shock(ShockKind::Energy);
        // Rules cost paperwork and slower work, and some of it is safer work.
        let drag = (1.0 - 0.04 * self.p(P::Regulation)) * (1.0 - self.shock(ShockKind::Output));
        a.iter_mut()
            .for_each(|x| *x *= drag.max(0.1) * self.variety);
        a[FOOD] *= (1.0 - self.shock(ShockKind::Harvest)).max(0.1);
        for (x, k) in a.iter_mut().zip(self.rule_gains()) {
            *x *= k;
        }
        if self.gov == Gov::Command {
            // Weak price signals and incentives, felt most in consumer goods and services.
            for (g, x) in a.iter_mut().enumerate() {
                *x *= if matches!(g, METAL | ENERGY | MACHINE) {
                    0.92
                } else {
                    0.72
                };
            }
        }
        a
    }

    /// Pays income to a group and withholds income tax. `extra` is added to the usual rate.
    fn pay(&mut self, pop: &mut Pop, gross: f64, extra: f64, reach: f64) {
        let creep = self.local.as_ref().map_or(0.0, |l| l.creep);
        let tax = gross * (self.p(P::IncomeTax) + creep + extra).clamp(0.0, 0.95) * reach;
        pop.money += gross - tax;
        pop.step_income += gross - tax;
        self.treasury += tax;
        self.flows.taken += tax;
    }

    /// Hires labor, runs firms and peasant plots, and pays wages.
    pub fn produce(&mut self, regs: &mut [Region], cx: &Ctx, total_regions: usize) -> Work {
        let dt = cx.dt;
        let mut w = Work {
            local: vec![u16::MAX; total_regions],
            ..Default::default()
        };
        for (i, r) in regs.iter().enumerate() {
            w.local[r.id as usize] = i as u16;
        }
        w.avail = std::array::from_fn(|g| unlocked(self.tech, g));
        w.modern = modernity(self.tech);
        let m = w.modern;
        w.tax_reach = (0.45
            + 0.2 * has(self.tech, T::Writing) as u8 as f64
            + 0.15 * has(self.tech, T::Law) as u8 as f64
            + 0.2 * m)
            * (0.6 + 0.4 * self.legitimacy);
        w.tax_reach = (w.tax_reach + self.rules.on(Ch::Reach)).clamp(0.0, 1.0);
        // Yearly budget totals follow what the last step brought in and paid out.
        let e = ease(1.5, dt);
        let f = &mut self.flows;
        f.revenue += (std::mem::take(&mut f.taken) / dt - f.revenue) * e;
        f.spending += (std::mem::take(&mut f.spent) / dt - f.spending) * e;

        let mut a = self.productivity();
        w.raw = a;
        let space = 1.0 + self.space_gain(&cx.frontier);
        for s in 0..NG {
            let wired: f64 = (0..NW).map(|c| MIX_NEW[s][c] * self.implants[c]).sum();
            a[s] *= space * (1.0 + cx.future.implant_gain * wired);
        }
        let tt = transport_tech(self.tech);
        let nr = regs.len();
        w.surplus = vec![[0.0; NC]; nr];
        w.kept = vec![[0.0; NC]; nr];
        w.idle = vec![[0.0; NW]; nr];
        w.idle_value = vec![0.0; nr];
        w.returns = vec![[(0.0, 0.0, 1.0); NG]; nr];
        if nr == 0 {
            return w;
        }

        let hours = self.p(P::WorkWeek) / 48.0;
        // Long weeks tire people, so output per hour falls.
        let hour_quality = 1.0 / (1.0 + 0.25 * (hours - 0.83).max(0.0));
        let writing = has(self.tech, T::Writing);
        let mut in_share = [0.0; NG];
        let mut in_eff = [1.0; NG];
        for s in 0..NG {
            let mut ln = 0.0;
            for j in 0..NG {
                let mut mu = INPUTS[s][j];
                if j == WOOD && !w.avail[ENERGY] {
                    mu += INPUTS[s][ENERGY];
                }
                if s == COMPUTE && j == ENERGY {
                    mu = (mu * cx.ai.energy_use).min(0.6);
                }
                if mu > 0.0 && w.avail[j] {
                    in_share[s] += mu;
                    ln += mu * (self.price[s] * self.fill[j].max(0.02) / self.price[j]).ln();
                }
            }
            in_eff[s] = (ln / (1.0 - in_share[s])).exp().clamp(0.15, 2.5);
        }

        let mix_of = |s: usize| -> [f64; NW] {
            let mut d: [f64; NW] = std::array::from_fn(|c| mix(MIX_OLD[s][c], MIX_NEW[s][c], m));
            if !writing {
                d[1] += d[2] + d[3];
                d[2] = 0.0;
                d[3] = 0.0;
            }
            d
        };
        let ai_cost = self.price[COMPUTE] * TASK_COMPUTE * cx.ai.compute_cost;
        self.adopt_ai(regs, cx, ai_cost);

        // Tasks done by machines earn their income for capital, not labor. The scale factor keeps
        // output unchanged for a firm of average capital intensity.
        let alpha = self.capital_share(m, cx.ai.capture);
        let scale: [f64; NG] =
            std::array::from_fn(|s| self.intensity[s].max(1e-6).powf(ALPHA[s] - alpha[s]));

        // Per region and sector: labor bundle price, hiring mix, productivity.
        struct Cell {
            cost: f64,
            hire: [f64; NW],
            compute: f64,
            prod: f64,
            net: f64,
        }
        let encl = enclosure(self.tech, self.gov);
        let harm = cx.future.damage * cx.warming * cx.warming;
        let climate = (1.0 - harm).max(0.2);
        let farm_climate = (1.0 - 2.0 * harm).max(0.2);
        let subsidy = self.p(P::WageSubsidy);
        let auto_tax = self.p(P::AutomationTax);
        // Firms count on their subsidy when they decide how much to make.
        let mut aid = self.sector_aid();
        for (x, size) in aid.iter_mut().zip(self.flows.sector) {
            *x = (*x * self.flows.gdp / size.max(1e-9)).clamp(0.0, 0.5);
        }
        let mixes: [[f64; NW]; NG] = std::array::from_fn(mix_of);
        let mut cells: Vec<Cell> = Vec::with_capacity(nr * NG);
        for (ri, r) in regs.iter().enumerate() {
            let tc = r.transport(tt);
            let local = self.local.as_ref().map_or(1.0, |l| l.rich(r.id));
            let strike = 1.0 - 0.35 * (r.unrest - 0.4).max(0.0) - 0.5 * r.occupied;
            let sl = &r.sector_labor;
            for s in 0..NG {
                if !w.avail[s] {
                    cells.push(Cell {
                        cost: 1.0,
                        hire: [0.0; 4],
                        compute: 0.0,
                        prod: 0.0,
                        net: 0.0,
                    });
                    continue;
                }
                let d = mixes[s];
                // Occupations are complements (elasticity 0.5): cheap office work does not replace
                // the need for hands, and the reverse.
                let mut root = 0.0;
                let mut eff = [0.0; NW];
                for c in 0..NW {
                    let phi = self.automation[s][c];
                    let wage = r.wage[c] * (1.0 - subsidy);
                    eff[c] = (1.0 - phi) * wage + phi * ai_cost * (1.0 + auto_tax);
                    root += d[c] * eff[c].max(1e-9).sqrt();
                }
                let cost = root * root;
                let mut hire = [0.0; NW];
                let mut compute = 0.0;
                for c in 0..NW {
                    let h = d[c] * (cost / eff[c].max(1e-9)).sqrt();
                    let phi = self.automation[s][c];
                    hire[c] = h * (1.0 - phi);
                    compute += h * phi;
                }
                let crowd =
                    |cap: f64, exp: f64| (cap / (sl[s] * 1.0 + 200.0)).powf(exp).clamp(0.05, 6.0);
                let nature = match s {
                    FOOD => crowd(r.land * encl, LAND_SHARE) * r.soil * r.harvest * farm_climate,
                    WOOD => crowd(r.forest * 9000.0, 0.4),
                    METAL => crowd((r.ore + self.space_ore) * 9000.0 + 60.0, 0.35),
                    ENERGY => crowd(self.energy_capacity(r) + 60.0, 0.35),
                    _ => 1.0 + 0.03 * (1.0 + (sl[MANUF] + sl[SERVICE]) / 1e5).ln(),
                };
                let prod = a[s]
                    * scale[s]
                    * nature
                    * in_eff[s]
                    * hour_quality
                    * strike.max(0.1)
                    * climate
                    * local;
                let carbon = if s == ENERGY {
                    1.0 - 0.6 * self.p(P::CarbonTax) * self.fossil_share(r)
                } else {
                    1.0
                };
                let net = self.price[s] * (1.0 - in_share[s]) * tc * carbon * (1.0 + aid[s]);
                let al = alpha[s];
                w.returns[ri][s] = (
                    al * net * prod / self.price[MACHINE],
                    (1.0 - al) * net * prod / cost,
                    (1.0 - al) / al,
                );
                cells.push(Cell {
                    cost,
                    hire,
                    compute,
                    prod,
                    net,
                });
            }
        }

        // Firms choose how much labor to use.
        let mut demand = vec![[0.0f64; NW]; nr];
        let mut hired = vec![0.0f64; nr * NG];
        let sector_out = self.tally.output;
        let trust = self.p(P::Antitrust);
        let hire_speed = ease(4.0, dt);
        // Brands, patents and loyal customers let modern firms charge above cost.
        // Where it is hard to start a firm, the ones that exist can charge more.
        let rivals = 0.02 * self.rules.on(Ch::Entry);
        let general =
            ((0.15 + 0.06 * has(self.tech, T::Internet) as u8 as f64) * m * (1.0 - 0.5 * trust)
                + self.rules.on(Ch::Markup)
                - rivals)
                .max(0.0);
        // Services cannot be stored, so empty tables lead to shorter shifts.
        let quiet: [f64; NG] =
            std::array::from_fn(|s| mix(1.0, self.busy[s].clamp(0.2, 1.0).powf(0.8), m));
        // Orders that go unfilled lead to longer shifts and more hiring at the posted price.
        let rush: [f64; NG] =
            std::array::from_fn(|s| mix(1.0, self.fill[s].max(0.7).powf(-4.9), m));
        let count = self.firms.len();
        // Position of each firm's region and sector in `cells`.
        let mut spot: Vec<u32> = Vec::with_capacity(count);
        let mut lure: Vec<f64> = Vec::with_capacity(count);
        let mut steep: Vec<f64> = Vec::with_capacity(count);
        let mut full: Vec<f64> = Vec::with_capacity(count);
        for f in &self.firms {
            let s = f.sector as usize;
            let at = w.local[f.region as usize] as usize * NG + s;
            let c = &cells[at];
            let al = alpha[s];
            let share = cx.firm_size * f.output / sector_out[s].max(1e-9);
            // Large firms hold back output to keep prices up.
            let markup = (1.0 - (share * 0.45 * (1.0 - 0.8 * trust)).min(0.4)) * (1.0 - general);
            let gross = (1.0 - al) * c.net * markup * c.prod * f.quality / c.cost;
            spot.push(at as u32);
            lure.push(gross.max(0.0));
            steep.push(1.0 / al);
            let stock = STOCK[s] * f.output;
            let glut = stock > 0.0 && f.inventory > stock;
            full.push(if glut { stock / f.inventory } else { 1.0 });
        }
        pow_each(&mut lure, &steep);
        pow_all(&mut full, 0.6);
        for (i, f) in self.firms.iter_mut().enumerate() {
            let s = f.sector as usize;
            let at = spot[i] as usize;
            let c = &cells[at];
            let mut want = f.capital * lure[i] * full[i].max(0.25);
            if SPOIL[s] > 100.0 {
                want *= quiet[s];
            }
            want *= rush[s];
            let cap = f.labor * (1.0 + 1.5 * dt.min(1.0)) + 0.2 * want;
            // Payroll must be covered by cash and expected sales.
            let funds = f.cash.max(0.0) + f.output * c.net * dt * 1.1;
            let payable = funds / (c.cost * dt);
            f.labor += (want.min(cap) - f.labor) * hire_speed;
            f.labor = f.labor.min(payable);
            hired[at] += f.labor;
        }
        for (at, c) in cells.iter().enumerate() {
            for k in 0..NW {
                demand[at / NG][k] += hired[at] * c.hire[k];
            }
        }

        // Labor markets by region and occupation.
        let sub_tech = a[FOOD] / BASE_A[FOOD];
        let tools = sub_tech.powf(0.75);
        let unions = (self.p(P::Unions) + self.rules.on(Ch::UnionPower)).clamp(0.0, 1.0);
        let (benefit, min_wage) = (self.jobless_benefit(), self.p(P::MinWage));
        let low_pay = self.rules.on(Ch::LowPay);
        let state_wage = self.p(P::StateMinWage);
        let sick = self.shock(ShockKind::Pandemic).clamp(0.0, 0.8);
        let total_workers: f64 = regs.iter().map(|r| r.pop[0].n).sum::<f64>() * PARTICIPATION;
        let drafted = (self.soldiers / total_workers.max(1.0)).min(0.4);
        let rent = match self.gov {
            Gov::Tribe => 0.04,
            Gov::Command => 0.02,
            Gov::Feudal => 0.24,
            _ => 0.18,
        };
        // Some people are always between jobs, more so where work means a payroll.
        let settled = mix(0.985, 0.947, m);
        let work = self.work_share();
        let (mut raises, mut raised, mut short) = (0.0, 1e-9, 0.0);
        let mut fills = vec![[0.0f64; NW]; nr];
        for (ri, r) in regs.iter_mut().enumerate() {
            let heads: [f64; NW] = std::array::from_fn(|c| {
                let well = 1.0 - sick * if c < 2 { 1.0 } else { 0.5 };
                r.pop[c].n * PARTICIPATION * work * well * if c == 0 { 1.0 - drafted } else { 1.0 }
            });
            r.labor = heads;
            let idle_before = (0..NW)
                .map(|c| (heads[c] - r.employed[c]).max(0.0))
                .sum::<f64>();
            let plots = r.land * (1.0 - encl);
            let peasant = |workers: f64| {
                // Peasant output per worker on household land. Tools reach them only partly.
                2.5 * tools
                    * (plots / (workers + 100.0)).powf(LAND_SHARE).min(1.5)
                    * r.soil
                    * r.harvest
                    * farm_climate
                    * (1.0 - 0.5 * r.occupied)
            };
            let fallback =
                peasant(idle_before.max(heads[0] * 0.02)) * (1.0 - rent) * self.price[FOOD];
            let avg_wage = {
                let e: f64 = r.employed.iter().sum();
                (0..NW).map(|c| r.employed[c] * r.wage[c]).sum::<f64>() / e.max(1.0)
            };
            let legal = self
                .local
                .as_ref()
                .map_or(0.0, |l| l.wage_floor(r.id, state_wage));
            // Studies find few lost jobs until the lowest wage passes about half of usual pay.
            let bite = (legal * avg_wage / r.wage[0].max(1e-9) - 0.65).clamp(0.0, 1.0);
            let mut worked = [0.0; NW];
            for c in 0..NW {
                let need = demand[ri][c] / hours;
                let floor = if c == 0 {
                    fallback * 1.02
                } else {
                    fallback * 1.05
                };
                let floor = floor.max(0.7 * benefit * avg_wage).max(min_wage * avg_wage);
                let x = r.wage[c] / hours.max(0.3) / floor.max(1e-9);
                let willing = if c == 0 {
                    let x4 = x.powi(6);
                    heads[c] * settled * x4 / (x4 + 0.8) * (1.0 - 0.3 * bite)
                } else {
                    heads[c] * settled
                };
                // Finding work takes time. After a slump most people who lost a job for good need
                // months or years to find the next one.
                let was = r.employed[c];
                let found = (willing - was).max(0.0) * ease(0.5, dt);
                let ready = willing.min((was + found).max(0.96 * willing));
                let willing = mix(willing, ready, m) * (1.0 - m * self.scarred);
                // Short staff means overtime, up to a point.
                let got = if need > willing {
                    let most = 0.13 * m + 1e-9;
                    let over = (need / willing.max(1e-9) - 1.0).max(0.0);
                    willing * (1.0 + most * (1.0 - (-over / most).exp()))
                } else {
                    need
                };
                short += (need - willing).max(0.0);
                let fill = if need > 1e-9 { got / need } else { 1.0 };
                fills[ri][c] = fill;
                r.employed[c] = got.min(willing);
                worked[c] = got * hours;
                // Wages follow tightness on top of the usual raise. Cuts are slower than raises.
                let tight = (need / willing.max(1.0)).clamp(0.3, 3.0).ln() + mix(0.03, 0.015, m);
                let speed = if tight > 0.0 {
                    mix(0.9, 0.16, m)
                } else {
                    mix(0.2, 0.1, m) * (1.0 - 0.6 * unions)
                };
                let tight = tight + if c < 2 { 0.02 * unions + low_pay } else { 0.0 };
                let step = (speed * tight).clamp(-0.5, 0.6) * dt + self.pay_trend * dt * m;
                // Trades nobody works in yet have no meaningful pay step.
                if got > 0.0 && step.is_finite() {
                    raises += step * got;
                    raised += got;
                }
                let lowest = floor.max(legal * avg_wage) * hours * 0.8;
                r.wage[c] = (r.wage[c] * step.exp()).max(lowest);
                if was + got > 0.0 && !r.wage[c].is_finite() {
                    r.wage[c] = floor;
                }
            }

            // Everyone without a job falls back on household land.
            let idle: [f64; NW] = std::array::from_fn(|c| (heads[c] - r.employed[c]).max(0.0));
            let all_idle: f64 = idle.iter().sum();
            let per = peasant(all_idle);
            w.idle[ri] = idle;
            w.idle_value[ri] = per * self.price[FOOD] / avg_wage.max(1e-9);
            let land_tax = self.p(P::LandTax) * w.tax_reach;
            let mut landlord = 0.0;
            for c in 0..NW {
                let y = per * idle[c] * dt;
                let rented = y * rent;
                let taxed = (y - rented) * land_tax;
                landlord += rented;
                let own = y - rented - taxed;
                let keep = own.min(r.pop[c].n * dt);
                w.kept[ri][c] = keep;
                w.surplus[ri][c] = own - keep;
                w.state_food += taxed;
            }
            let keep = landlord.min(r.pop[4].n * 1.2 * dt);
            w.kept[ri][4] = keep;
            w.surplus[ri][4] += landlord - keep;
            let y_all = per * all_idle * dt;
            // Garden plots of the jobless are not counted as output in modern accounts.
            w.value_added += y_all * self.price[FOOD] * (1.0 - 0.8 * m);
            r.sector_labor = [0.0; NG];
            let strain = (heads.iter().sum::<f64>() / (r.land * sub_tech * 2.2 + 1.0)).min(2.0);
            r.soil += (0.02 * (1.0 - r.soil) - 0.012 * (strain - 0.6).max(0.0) * r.soil) * dt;
            r.soil = r.soil.clamp(0.4, 1.0);
            r.forest += (0.03 * r.forest * (1.0 - r.forest / r.forest_max.max(0.01))) * dt;
        }

        // Skills and contacts fade in people who stay out of work. A boom brings them back sooner.
        let heads: f64 = regs.iter().flat_map(|r| r.labor).sum::<f64>().max(1.0);
        let busy: f64 = regs.iter().flat_map(|r| r.employed).sum();
        let out = 0.55 * (settled - busy / heads - self.guess.of(G::ScarFrom)).clamp(0.0, 0.2);
        self.scarred += self.guess.of(G::ScarIn) * (out - self.scarred).max(0.0) * dt
            - self.scarred
                * ease(
                    self.guess.of(G::ScarOut)
                        + self.guess.of(G::ScarBoom) * (short / heads).min(0.2),
                    dt,
                );

        // Next year's raise is guessed from recent raises and from prices.
        // People expect the inflation target while the central bank keeps close to it. Under gold
        // they expect prices to stay where they are.
        let gold = if self.fiat() {
            0.0
        } else {
            self.p(P::GoldStandard)
        };
        let aim = self.p(P::InflationTarget) + self.rules.on(Ch::InflationDrift);
        let target = aim * (1.0 - gold);
        let miss = (self.inflation - target).abs();
        let steady = 0.6 * self.rate_grip() * m * (-miss / 0.03).exp();
        let anchor = steady.max(0.8 * gold);
        let expected = self.inflation + (target - self.inflation) * anchor;
        // Where unions are strong, contracts raise pay with prices that run ahead of it.
        let chase =
            self.guess.of(G::PayChase) * unions * m * (self.inflation - target).clamp(0.0, 0.1);
        let usual = 0.5 * (1.0 - 0.6 * gold) * raises / raised / dt + 0.5 * expected + chase;
        // Firms whose profits are squeezed give smaller raises, and the reverse.
        let fair: f64 = (0..NG)
            .map(|s| self.flows.sector[s] * (1.0 - alpha[s]) * (1.0 - general))
            .sum::<f64>()
            / self.flows.sector.iter().sum::<f64>().max(1e-9);
        let paid = self.flows.wages / self.flows.gdp.max(1e-9);
        let squeeze = (fair.max(0.05) / paid.max(0.05)).ln().clamp(-0.3, 0.3);
        let usual = usual + 0.4 * squeeze;
        // Few employers cut pay in money terms. Metal money and poor countries know no such habit.
        let habit = if self.fiat() { (1.6 * m).min(1.0) } else { 0.0 };
        let floor = 0.15 * habit - 0.15;
        // Raises also share out the growth in what a worker makes.
        let staff: f64 = regs.iter().flat_map(|r| r.employed).sum::<f64>().max(1.0);
        let each = self.flows.real_gdp / staff;
        if self.past_output <= 0.0 {
            self.past_output = each;
        }
        self.past_output += (each - self.past_output) * ease(0.2, dt);
        let growth = 0.2 * (each / self.past_output.max(1e-9)).ln();
        let usual = usual + 0.3 * habit * growth.clamp(0.0, 0.05);
        self.pay_trend += (usual.clamp(floor, 1.0) - self.pay_trend) * ease(0.7, dt);

        // Output and wage payments.
        let mut pay = vec![[0.0f64; NW]; nr];
        let crew: [f64; NG] = std::array::from_fn(|s| {
            (self.intensity[s] * 1.15 / w.modern.clamp(0.05, 1.0)).max(1e-9)
        });
        let mut energy_out = vec![0.0f64; nr];
        let mut subsidy_paid = 0.0;
        let output_ease = ease(2.0, dt);
        let mut sector_va = [0.0; NG];
        let (mut sum_k, mut sum_l) = ([0.0; NG], [0.0; NG]);

        // Firms of one sector in one region share wages, staffing and freight.
        struct Yard {
            /// Pay per unit of labor wanted, by occupation.
            bill: [f64; NW],
            wages: f64,
            /// Share of the crew that could be found.
            staff: f64,
            made: f64,
            freight: f64,
        }
        let mut yards: Vec<Yard> = Vec::with_capacity(cells.len());
        for (at, c) in cells.iter().enumerate() {
            let r = &regs[at / NG];
            let found = &fills[at / NG];
            // `wage` already moved this step, which only shifts pay by one step.
            let bill: [f64; NW] = std::array::from_fn(|k| c.hire[k] * found[k] * r.wage[k] * dt);
            let ai_value = c.compute * ai_cost;
            let filled = (0..NW)
                .map(|k| found[k] * c.hire[k] * r.wage[k])
                .sum::<f64>()
                + ai_value * self.fill[COMPUTE];
            let total = (0..NW).map(|k| c.hire[k] * r.wage[k]).sum::<f64>() + ai_value + 1e-12;
            yards.push(Yard {
                bill,
                wages: bill.iter().sum(),
                staff: (filled / total).clamp(0.0, 1.0),
                made: 0.0,
                freight: r.transport(tt),
            });
        }
        let mut totals = Totals::default();
        // Machines built for a full crew stand idle when workers are laid off.
        let (mut gear, slope) = (lure, &mut steep);
        for (i, f) in self.firms.iter().enumerate() {
            let s = f.sector as usize;
            let labor = f.labor * yards[spot[i] as usize].staff;
            let each = f.capital.max(0.0) * self.shifts[s] / labor.max(1e-12);
            gear[i] = each.min(crew[s]);
            slope[i] = alpha[s];
        }
        pow_each(&mut gear, slope);
        for (i, f) in self.firms.iter_mut().enumerate() {
            let s = f.sector as usize;
            let at = spot[i] as usize;
            let (c, yard) = (&cells[at], &mut yards[at]);
            let labor = (f.labor * yard.staff).max(0.0);
            let made = c.prod * f.quality * labor * gear[i] * dt * yard.freight;
            yard.made += made;
            f.inventory += made;
            f.output += (made / dt - f.output) * output_ease;
            let wages = f.labor * yard.wages * (1.0 - subsidy);
            f.cash -= wages;
            f.cost = wages;
            f.age += dt;
            sum_k[s] += f.capital;
            totals.stock[s] += f.inventory;
            totals.output[s] += f.output;
            totals.labor[s] += f.labor;
            totals.cash += f.cash;
        }
        self.tally.output = totals.output;
        w.firms = totals;
        for (at, yard) in yards.iter().enumerate() {
            let (ri, s) = (at / NG, at % NG);
            let (r, made) = (&mut regs[ri], yard.made);
            for k in 0..NW {
                pay[ri][k] += hired[at] * yard.bill[k];
            }
            let wages = hired[at] * yard.wages;
            w.wage_bill += wages;
            subsidy_paid += wages * subsidy;
            // Compute is bought in the market phase. Remember the bill in quantity terms.
            w.compute_need +=
                hired[at] * cells[at].compute * dt * TASK_COMPUTE * cx.ai.compute_cost;
            r.sector_labor[s] += hired[at] * yard.staff;
            sum_l[s] += hired[at] * yard.staff;
            sector_va[s] += made * self.price[s] * (1.0 - in_share[s]);
            match s {
                WOOD => r.forest = (r.forest - made / 6.0e6).max(r.forest_max * 0.03),
                METAL => r.ore = (r.ore - made * DEPLETION).max(0.0),
                ENERGY => energy_out[ri] += made,
                _ => {}
            }
        }
        self.treasury -= subsidy_paid;
        self.flows.spent += subsidy_paid;
        let mut fossil = 0.0;
        for (ri, r) in regs.iter_mut().enumerate() {
            let used = energy_out[ri] * self.fossil_share(r);
            fossil += used;
            if has(self.tech, T::Combustion) && r.oil > 0.0 {
                let oil = r.oil / (r.oil + r.coal + 1e-9);
                r.oil = (r.oil - used * oil * DEPLETION).max(0.0);
                r.coal = (r.coal - used * (1.0 - oil) * DEPLETION).max(0.0);
            } else {
                r.coal = (r.coal - used * DEPLETION).max(0.0);
            }
            // People with implants earn more, out of the same wage bill.
            let boost: [f64; NW] =
                std::array::from_fn(|k| 1.0 + cx.future.implant_gain * self.implants[k]);
            let bill: f64 = pay[ri].iter().sum();
            let raised: f64 = (0..NW).map(|k| pay[ri][k] * boost[k]).sum();
            for k in 0..NW {
                let gross = pay[ri][k] * boost[k] * bill / raised.max(1e-12);
                let payroll = self.extra_payroll(k);
                self.pay(
                    &mut r.pop[k],
                    gross,
                    payroll + self.extra_top(k),
                    w.tax_reach,
                );
                if let Some(l) = &mut self.local {
                    l.paid_in += gross * payroll * w.tax_reach;
                }
            }
        }
        let e = ease(2.0, dt);
        for s in 0..NG {
            if sum_l[s] > 1.0 && sum_k[s] > 0.0 {
                let x = sum_k[s] / sum_l[s];
                if self.intensity[s] > 0.0 {
                    let u = (self.intensity[s] / x).clamp(0.8, 1.2).powf(0.7 * m);
                    self.shifts[s] += (u - self.shifts[s]) * ease(6.0, dt);
                }
                self.intensity[s] += (x - self.intensity[s]) * ease(0.5, dt);
            }
        }
        self.flows.emissions += (fossil / dt - self.flows.emissions) * e;
        w.sector_added = sector_va;
        for s in 0..NG {
            w.value_added += sector_va[s];
            self.flows.sector[s] += (sector_va[s] / dt - self.flows.sector[s]) * e;
        }
        w
    }

    /// Capital's share of income by sector, which grows as machines take over tasks.
    fn capital_share(&self, m: f64, capture: f64) -> [f64; NG] {
        std::array::from_fn(|s| {
            let done: f64 = (0..NW)
                .map(|c| mix(MIX_OLD[s][c], MIX_NEW[s][c], m) * self.automation[s][c])
                .sum();
            let base = ALPHA[s] + 0.05 * has(self.tech, T::Internet) as u8 as f64;
            let base = base + 0.03 * m;
            base + (1.0 - base) * capture * done
        })
    }

    /// Usable energy sites, in the same worker units as farmland.
    fn energy_capacity(&self, r: &Region) -> f64 {
        let oil = has(self.tech, T::Combustion) as u8 as f64;
        let clean = 2.0 * has(self.tech, T::Nuclear) as u8 as f64
            + 14.0 * self.clean
            + 12.0 * has(self.tech, T::Fusion) as u8 as f64;
        (r.coal + 1.6 * oil * r.oil + clean) * 9000.0
    }

    fn fossil_share(&self, r: &Region) -> f64 {
        let oil = has(self.tech, T::Combustion) as u8 as f64;
        let fuel = (r.coal + 1.6 * oil * r.oil) * 9000.0;
        let shift = 1.0 - 0.7 * self.p(P::CarbonTax);
        (1.0 - self.clean) * fuel * shift
            / (self.energy_capacity(r) - 126_000.0 * self.clean - fuel * (1.0 - shift) + 60.0)
    }

    /// Creates a plausible set of firms, prices and wages for an advanced start.
    pub fn seed_firms(&mut self, regs: &mut [Region], quota: usize) {
        let m = modernity(self.tech);
        let a = self.productivity();
        for g in 0..NG {
            self.price[g] = (BASE_A[g] / a[g]).powf(1.0 / (1.0 - 0.6 * ALPHA[g]));
        }
        self.plan_price = self.price;
        self.price_index = (0.35 * self.price[FOOD].ln()
            + 0.08 * self.price[ENERGY].ln()
            + 0.30 * self.price[MANUF].ln()
            + 0.27 * self.price[SERVICE].ln())
        .exp();
        self.deflator = self.price_index;
        let old = [0.55, 0.03, 0.02, 0.02, 0.17, 0.09, 0.11, 0.01, 0.0];
        let new = [0.05, 0.01, 0.02, 0.02, 0.17, 0.13, 0.40, 0.19, 0.01];
        let pk = self.price[MACHINE];
        let people: f64 = regs.iter().map(Region::people).sum::<f64>().max(1.0);
        for r in regs.iter_mut() {
            let n = r.people();
            let base = 2.0 * (self.price[FOOD] * a[FOOD] / BASE_A[FOOD]).max(0.3);
            r.wage = [base, base * 1.5, base * 2.0, base * 3.2];
            let slots = (quota as f64 * 0.7 * n / people).max(6.0);
            for s in 0..NG {
                if !unlocked(self.tech, s) {
                    continue;
                }
                let rich = match s {
                    METAL => (r.ore / 2.0).min(2.0),
                    WOOD => (r.forest / 4.0).min(2.0),
                    ENERGY => ((r.coal + r.oil) / 2.0).clamp(0.05, 2.0),
                    _ => 1.0,
                };
                let part = mix(old[s], new[s], m) * rich;
                let workers = n * PARTICIPATION * 0.9 * part;
                let count = ((slots * part) as usize).max(1);
                let ratio =
                    (ALPHA[s] * self.price[s] * a[s] / (0.22 * pk)).powf(1.0 / (1.0 - ALPHA[s]));
                r.sector_labor[s] = workers;
                for _ in 0..count {
                    let labor = workers / count as f64;
                    let capital = labor * ratio;
                    let output = a[s] * capital.powf(ALPHA[s]) * labor.powf(1.0 - ALPHA[s]);
                    self.firms.push(Firm {
                        region: r.id,
                        sector: s as u8,
                        bank: u8::MAX,
                        capital,
                        labor,
                        inventory: output * STOCK[s],
                        cash: 0.0,
                        loan: 0.0,
                        quality: (1.0 + 0.12 * self.rng.normal()).clamp(0.6, 1.6),
                        profit_rate: 0.12,
                        age: 5.0,
                        output,
                        cost: 0.0,
                    });
                }
            }
            r.employed = std::array::from_fn(|c| r.pop[c].n * PARTICIPATION * 0.9);
            r.labor = std::array::from_fn(|c| r.pop[c].n * PARTICIPATION);
        }
        self.recount();
    }

    /// Moves task automation toward what is possible, profitable and allowed.
    fn adopt_ai(&mut self, regs: &[Region], cx: &Ctx, ai_cost: f64) {
        if !has(self.tech, T::MachineLearning) {
            return;
        }
        let smooth = |x: f64| {
            let x = x.clamp(0.0, 1.0);
            x * x * (3.0 - 2.0 * x)
        };
        let mut wage = [0.0; NW];
        let mut heads = 1e-9;
        for r in regs {
            let n = r.people();
            heads += n;
            for c in 0..NW {
                wage[c] += r.wage[c] * n;
            }
        }
        let could = [
            0.85 * smooth((self.ai_body - 0.15) / 0.8),
            0.85 * smooth((self.ai_body - 0.05) / 0.85) * (0.4 + 0.6 * self.ai_mind),
            0.96 * smooth(self.ai_mind / 0.6),
            0.93 * smooth((self.ai_mind - 0.15) / 0.75),
        ];
        let caps = [
            P::AiPhysicalCap,
            P::AiPhysicalCap,
            P::AiOfficeCap,
            P::AiOfficeCap,
        ];
        let office = self.rules.times(Ch::OfficeAiLimit);
        // Unions strike against machines when many have just lost their jobs.
        let labor: f64 = regs.iter().flat_map(|r| r.labor).sum::<f64>().max(1.0);
        let lost = (self.flows.jobless / labor - self.usual_jobless).clamp(0.0, 0.1) * 10.0;
        let calm = (1.0 - self.guess.of(G::Strikes) * self.p(P::Unions) * lost).max(0.1);
        for s in 0..NG {
            for c in 0..NW {
                let cost = ai_cost * (1.0 + self.p(P::AutomationTax));
                let gain = (wage[c] / heads / cost.max(1e-9)).ln();
                let paying = 1.0 / (1.0 + (-3.0 * gain).exp());
                let allowed = if c < 2 { 1.0 } else { office };
                let goal = (could[c] * paying * allowed).min(self.p(caps[c]));
                // In-person services keep more human tasks.
                let goal = goal * if s == SERVICE { 0.8 } else { 1.0 };
                let speed = 0.22
                    * cx.ai.adoption
                    * calm
                    * (1.0 - 0.9 * self.p(P::AiSlowdown))
                    * self
                        .rules
                        .times(if c < 2 { Ch::Robots } else { Ch::OfficeAi });
                let new = &mut self.new_tasks[s][c];
                let gross = (self.automation[s][c] + *new).min(1.0);
                *new += (0.45 * cx.ai.new_jobs * gross - *new) * ease(0.07, cx.dt);
                *new = new.clamp(0.0, gross);
                let net_goal = (goal - *new).max(0.0);
                let up = net_goal > self.automation[s][c];
                self.automation[s][c] +=
                    (net_goal - self.automation[s][c]) * ease(if up { speed } else { 0.5 }, cx.dt);
            }
        }
    }

    /// Government budget, household and firm spending, price setting, and finance.
    pub fn market(&mut self, regs: &mut [Region], cx: &Ctx, mut w: Work) {
        let dt = cx.dt;
        if regs.is_empty() {
            return;
        }
        let m = w.modern;
        self.run_mood(regs, dt);
        self.take_tribute(regs);
        let hoard = self.hoarding();
        let mut gov = [0.0f64; NG];
        self.run_budget(regs, &mut w, &mut gov, cx.year, dt);

        let p = self.price;
        let wants: [f64; NG] = {
            let mut b: [f64; NG] = std::array::from_fn(|g| {
                if w.avail[g] {
                    mix(WANTS_OLD[g], WANTS_NEW[g], m)
                } else {
                    0.0
                }
            });
            if w.avail[COMPUTE] {
                b[COMPUTE] += 0.05 * self.ai_mind;
            }
            let t: f64 = b.iter().sum();
            b.map(|x| x / t)
        };
        let wants = {
            // Homes and cars are bought on credit and in good times.
            let ease_up = self.house_price.powf(0.6) * self.mood.max(0.1).powf(0.5);
            // More building means more spending on it.
            let sites = self
                .local
                .as_ref()
                .map_or(1.0, |l| (l.building / 0.0099).powf(0.4));
            let mut b = wants;
            b[MACHINE] *= mix(1.0, (ease_up * sites).clamp(0.2, 1.8), m);
            let t: f64 = b.iter().sum();
            b.map(|x| x / t)
        };
        let vat = 1.0 + self.p(P::SalesTax) * w.tax_reach;
        let mut spend = gov;
        let (food_price, heat) = (p[FOOD] * vat, if w.avail[ENERGY] { ENERGY } else { WOOD });
        let mut budgets = vec![[[0.0f64; NG]; NC]; regs.len()];
        let mut saved = 0.0;
        let share_price = self.share_price;
        // When savings pile up unused, returns are poor and people save less.
        let now = (self.pool / (0.12 * self.flows.gdp + 1e-9)).clamp(0.0, 1.0);
        self.glut += (now - self.glut) * ease(0.25, dt);
        let glut = self.glut;
        // Saving pays more when real interest rates are high.
        let real = (self.policy_rate - self.inflation).clamp(-0.05, 0.12);
        let thrift = (1.0 + 12.0 * m * (real - 0.015)).max(0.2);
        let spend_ease = ease(0.94, dt);
        let caution = self.caution();
        for (ri, r) in regs.iter_mut().enumerate() {
            for c in 0..NC {
                let q = &mut r.pop[c];
                if q.n < 1.0 {
                    continue;
                }
                let food_need = (q.n * dt - w.kept[ri][c]).max(0.0) * food_price * 1.02;
                let heat_need = q.n * 0.08 * dt * p[heat] * vat;
                // Income includes harvest surplus that is about to be sold.
                let sale = w.surplus[ri][c] * p[FOOD] * 0.9;
                let yearly = q.income.max(q.step_income / dt * 0.3);
                let buffer = CASH[c] * yearly * hoard;
                let mut can =
                    q.step_income + sale + (q.money - q.step_income - buffer) * spend_ease;
                can = can.clamp(0.0, q.money.max(0.0) * 0.97);
                let need = food_need + heat_need;
                can = can.max(need.min(q.money.max(0.0) * 0.97));
                let basic = need.min(can);
                let extra = can - basic;
                let above = (q.step_income - need).max(0.0);
                let save = (above * SAVING[c] * thrift * (1.0 - 0.9 * glut)).min(extra);
                q.money -= save;
                q.equity += save / share_price;
                saved += save;
                let aside = ((extra - save) * caution)
                    .min((q.money - save) * 0.5)
                    .max(0.0);
                q.money -= aside;
                q.equity += aside / share_price;
                saved += aside;
                let rest = extra - save - aside;
                let b = &mut budgets[ri][c];
                if need > 0.0 {
                    b[FOOD] = basic * food_need / need;
                    b[heat] += basic * heat_need / need;
                }
                for g in 0..NG {
                    b[g] += rest * wants[g];
                    spend[g] += b[g] / vat;
                }
            }
        }
        self.pool += saved;

        // Firms order inputs and new capital.
        let mut in_bill = [0.0; NG];
        let mut mu = [[0.0f64; NG]; NG];
        for s in 0..NG {
            for j in 0..NG {
                let mut x = INPUTS[s][j];
                if j == WOOD && !w.avail[ENERGY] {
                    x += INPUTS[s][ENERGY];
                }
                if s == COMPUTE && j == ENERGY {
                    x = (x * cx.ai.energy_use).min(0.6);
                }
                if w.avail[j] {
                    mu[s][j] = x;
                }
            }
        }
        for s in 0..NG {
            in_bill[s] = w.firms.output[s] * dt * p[s];
            for j in 0..NG {
                spend[j] += in_bill[s] * mu[s][j];
            }
        }
        spend[COMPUTE] += w.compute_need * p[COMPUTE];
        let loan_rate = self.loan_rate();
        self.run_homes(regs, loan_rate, dt);
        let mut plans: Vec<f64> = Vec::with_capacity(self.firms.len());
        self.lend_and_plan(dt, loan_rate, &w.shipped, &mut plans);
        spend[MACHINE] += plans.iter().sum::<f64>();

        // Clear each market.
        let (supply, made) = (w.firms.stock, w.firms.output);
        let peasants: f64 = w.surplus.iter().flatten().sum::<f64>() + w.state_food;
        let a = w.raw;
        let controls = self.p(P::PriceControls);
        let mut fill = [0.0; NG];
        let mut sold = [0.0; NG];
        // Energy clears first, because sellers of other goods pass on what it costs them.
        for g in [
            ENERGY, FOOD, WOOD, METAL, MANUF, MACHINE, SERVICE, KNOW, COMPUTE,
        ] {
            if !w.avail[g] {
                continue;
            }
            let loose = supply[g] + self.import_stock[g] + if g == FOOD { peasants } else { 0.0 };
            let hold = (STOCK[g] * made[g]).min(loose * 0.6);
            let want = spend[g] / p[g];
            // Sellers rebuild or run down stocks over months, not at once.
            let flow =
                (made[g] * dt + if g == FOOD { peasants } else { 0.0 } + self.import_stock[g])
                    .min(loose);
            let offer = (flow + (loose - flow - hold) * ease(1.1, dt)).max(0.1 * loose);
            let gap = ((want + 1e-9) / (offer + 1e-6)).clamp(0.05, 20.0).ln();
            let rate = (gap * ease(PRICE_SPEED[g] * mix(0.57, 0.2, m), dt)).clamp(-1.0, 1.0);
            // With almost nothing for sale there are no trades to reveal a higher price. Buyers
            // still offer more until making the good would clearly pay.
            let fair = p[FOOD] * (a[FOOD] / BASE_A[FOOD]) * (BASE_A[g] / a[g]);
            let top = match p[g] {
                x if x < 4.0 * fair => dt,
                x if x < 40.0 * p[FOOD] => 0.05 * dt,
                _ => 0.0,
            };
            let rate = if loose < 0.03 * want {
                rate.min(top)
            } else {
                rate
            };
            let rate = if rate > 0.0 {
                rate * (1.0 - 0.95 * controls)
            } else {
                rate
            };
            let rate = if g == ENERGY {
                rate
            } else {
                let dearer = (self.price[ENERGY] / p[ENERGY]).ln().clamp(-0.3, 0.3);
                rate + self.guess.of(G::EnergyPass) * m * INPUTS[g][ENERGY] * dearer
            };
            // Sellers hold out rather than give goods away, and buyers have limits too.
            let (low, high) = if g == FOOD {
                (1e-6, 1e9)
            } else {
                (0.015 * p[FOOD], 150.0 * p[FOOD])
            };
            self.price[g] = (p[g] * rate.exp()).clamp(low, high);
            let want = spend[g] / self.price[g];
            fill[g] = if want > 0.0 {
                (loose / want).min(1.0)
            } else {
                1.0
            };
            sold[g] = if loose > 0.0 {
                (want / loose).min(1.0)
            } else {
                0.0
            };
        }
        for g in 0..NG {
            // An hour of service that nobody bought was never output.
            if SPOIL[g] > 100.0 {
                w.value_added -= w.sector_added[g] * (1.0 - sold[g]);
            }
            self.busy[g] += (sold[g] - self.busy[g]) * ease(4.0, dt);
            self.fill[g] += (fill[g].max(0.02) - self.fill[g]) * ease(4.0, dt);
        }
        let p = self.price;

        // Households pay and eat.
        let base_basket = p[FOOD] + 0.08 * p[heat];
        let live_ease = ease(1.5, dt);
        for (ri, r) in regs.iter_mut().enumerate() {
            for c in 0..NC {
                let q = &mut r.pop[c];
                let sale = w.surplus[ri][c] * sold[FOOD] * p[FOOD];
                self.pay(q, sale, 0.0, w.tax_reach);
                if q.n < 1.0 {
                    continue;
                }
                let mut paid = 0.0;
                for g in 0..NG {
                    paid += budgets[ri][c][g] * fill[g];
                    if g == MACHINE {
                        w.built += budgets[ri][c][g] * fill[g];
                    }
                }
                q.money -= paid;
                let tax = paid * (1.0 - 1.0 / vat);
                self.treasury += tax;
                self.flows.taken += tax;
                let eaten = w.kept[ri][c] + budgets[ri][c][FOOD] * fill[FOOD] / (p[FOOD] * vat);
                q.food = (eaten / (q.n * dt)).min(2.5);
                let real = (q.step_income + w.kept[ri][c] * p[FOOD]) / dt / (q.n * base_basket);
                q.living += (real - q.living) * live_ease;
                q.income += (q.step_income / dt - q.income) * live_ease;
                q.step_income = 0.0;
            }
        }
        let tithe = w.state_food * sold[FOOD] * p[FOOD];
        self.treasury += tithe;
        self.flows.taken += tithe;
        for g in 0..NG {
            self.treasury -= gov[g] * fill[g];
            let q = self.import_stock[g] * sold[g];
            self.importer_cash += q * p[g];
            self.import_stock[g] -= q;
            self.import_stock[g] *= (-SPOIL[g] * dt).exp();
        }

        self.settle_firms(regs, &w, &mu, &mut plans, &sold, &fill, loan_rate, cx);
        self.enter_firms(regs, &w, cx);
        self.run_banks(regs, w.tax_reach, dt);
        self.run_money(regs, dt);
        self.finish(regs, &w, dt);
    }

    fn loan_rate(&self) -> f64 {
        self.policy_rate + 0.02 + 0.12 * self.panic
    }

    /// Bank lending limits and firm investment budgets.
    fn lend_and_plan(
        &mut self,
        dt: f64,
        loan_rate: f64,
        shipped: &[f64; NG],
        plans: &mut Vec<f64>,
    ) {
        let pk = self.price[MACHINE];
        let hurdle =
            (loan_rate - self.inflation).clamp(0.0, 0.25) + 0.04 + self.rules.on(Ch::Invest);
        let rule = self.p(P::BankCapital).max(0.03);
        let home_debt: f64 = self.home_debt.iter().sum();
        let equity: f64 = self.banks.iter().map(|b| b.equity.max(0.0)).sum::<f64>() + 1e-9;
        let lent: f64 = self.banks.iter().map(|b| b.loans).sum::<f64>() + home_debt;
        let free = self.reserve_room(lent);
        let mut room: Vec<f64> = self
            .banks
            .iter()
            .map(|b| {
                let homes = home_debt * b.equity.max(0.0) / equity;
                (b.equity / rule - b.loans - homes).max(0.0)
                    * (1.0 - self.panic)
                    * free
                    * ease(1.2, dt)
            })
            .collect();
        let m = modernity(self.tech);
        let mood = 1.0 - m * (1.0 - self.mood);
        // Firms borrow against their equipment because loans cost less than their own money.
        let gear = 0.59 * m * m * mood * (1.0 - 0.8 * self.panic);
        let cash_need = 0.08 * self.hoarding();
        let calm = 1.0
            - m * (self.guess.of(G::WaryFirms) * self.wary
                + self.guess.of(G::DearFirms) * (self.felt_rate - 0.025).clamp(0.0, 0.12));
        let (nerve, borrow_ease) = (mood.powf(1.1) * calm.max(0.2), ease(0.3, dt));
        for f in &mut self.firms {
            let s = f.sector as usize;
            // Exports leave the warehouse and are paid for.
            let sent = f.inventory * shipped[s];
            f.inventory -= sent;
            f.cash += sent * self.price[s];
            let d = DEPRECIATION[s];
            let value = f.capital * pk;
            let grow = ((d + 0.33 * (f.profit_rate - hurdle)) * nerve).clamp(0.0, 0.45);
            let mut want = value * grow * dt;
            if f.age < 1.5 {
                want = want.max(f.cash * 0.9);
            }
            let working = f.cost / dt * cash_need;
            let own = (f.cash - working).max(0.0);
            if want > own && f.loan < 0.55 * value && f.profit_rate > hurdle {
                if let Some(r) = room.get_mut(f.bank as usize) {
                    let x = (want - own).min(0.55 * value - f.loan).min(*r).max(0.0);
                    *r -= x;
                    f.loan += x;
                    f.cash += x;
                    self.banks[f.bank as usize].loans += x;
                }
            }
            let gap = gear * value - f.loan;
            if gap > 0.0 && f.profit_rate > hurdle * 0.5 {
                if let Some(r) = room.get_mut(f.bank as usize) {
                    let x = (gap * borrow_ease).min(*r);
                    *r -= x;
                    f.loan += x;
                    f.cash += x;
                    self.banks[f.bank as usize].loans += x;
                }
            }
            plans.push(want.min((f.cash - working).max(0.0)));
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn settle_firms(
        &mut self,
        regs: &mut [Region],
        w: &Work,
        mu: &[[f64; NG]; NG],
        plans: &mut Vec<f64>,
        sold: &[f64; NG],
        fill: &[f64; NG],
        loan_rate: f64,
        cx: &Ctx,
    ) {
        let dt = cx.dt;
        let p = self.price;
        let pk = p[MACHINE];
        let (per_pk, per_dt) = (1.0 / pk, 1.0 / dt);
        let old: [f64; NG] = std::array::from_fn(|s| (0..NG).map(|j| mu[s][j] * fill[j]).sum());
        // The planned bill used pre-clearing prices, so use the same basis here.
        let ai_bill = w.compute_need * self.plan_price[COMPUTE] * fill[COMPUTE];
        let ai_base: f64 = (0..NG).map(|s| w.firms.labor[s] * self.ai_share(s)).sum();
        let auto_tax = self.p(P::AutomationTax);
        // Computing can be done anywhere, so a high tax at home sends part of the profit abroad on
        // paper.
        let ctax = self.p(P::ComputeTax);
        let ctax = ctax * (1.0 - 0.8 * ctax);
        let ptax = self.p(P::ProfitTax) * w.tax_reach;
        let national = self.p(P::NationalizeAi);
        let (mut dividends, mut ai_dividends, mut state) = (0.0, 0.0, 0.0);
        let owned = self.p(P::StateOwnership);
        let m = w.modern;
        let gear = 0.59 * m * m * (1.0 - m * (1.0 - self.mood)) * (1.0 - 0.8 * self.panic);
        let mut tax_total = 0.0;
        let mut profits = 0.0;
        let mut invested = 0.0;
        let mut failures = 0.0;
        let mut pool_loss = 0.0;
        let plan_price = self.plan_price;
        let left: [f64; NG] = std::array::from_fn(|s| (1.0 - sold[s]) * (-SPOIL[s] * dt).exp());
        let (profit_ease, pay_ease) = (ease(1.5, dt), ease(2.0, dt));
        let shock = 0.05 * dt.sqrt();
        let ai_part: [f64; NG] = std::array::from_fn(|s| self.ai_share(s));
        let sales: [f64; NG] = std::array::from_fn(|s| w.firms.stock[s] * sold[s] * p[s] + 1e-9);
        let mut aid_rate = self.sector_aid().map(|x| x * self.flows.gdp * dt);
        for (x, sales) in aid_rate.iter_mut().zip(sales) {
            *x /= sales;
        }
        let ai_rate = if ai_base > 0.0 {
            ai_part.map(|x| ai_bill * x / ai_base)
        } else {
            [0.0; NG]
        };
        let mut aid_paid = 0.0;
        let least = 0.02 * self.typical_capital;
        let mut tally = Tally {
            output: w.firms.output,
            ..Default::default()
        };
        // The last healthy firm of each trade and region, which buys what failed ones leave behind.
        let mut heirs = vec![usize::MAX; regs.len() * NG];
        let mut i = 0;
        while i < self.firms.len() {
            let f = &mut self.firms[i];
            let s = f.sector as usize;
            let inputs = f.output * dt * plan_price[s] * old[s];
            let ai = f.labor * ai_rate[s];
            let robot_tax = ai * auto_tax;
            tax_total += robot_tax;
            let revenue = f.inventory * sold[s] * p[s];
            f.inventory *= left[s];
            let interest = f.loan * loan_rate * dt;
            f.cost += inputs + ai + robot_tax + interest;
            let aid = aid_rate[s] * revenue;
            aid_paid += aid;
            f.cash += revenue + aid - inputs - ai - robot_tax - interest;
            if let Some(b) = self.banks.get_mut(f.bank as usize) {
                b.equity += interest;
            }
            let spend = plans[i] * fill[MACHINE];
            f.cash -= spend;
            invested += spend;
            let worn = f.capital * DEPRECIATION[s];
            let profit = revenue + aid - f.cost - worn * pk * dt;
            profits += profit;
            let value = f.capital * pk + 1e-9;
            f.capital += spend * per_pk - worn * dt;
            let r = (profit * per_dt / value).clamp(-1.0, 1.5);
            f.profit_rate += (r - f.profit_rate) * profit_ease;
            if profit > 0.0 {
                let t = profit * (ptax + if s == COMPUTE { ctax } else { 0.0 }).min(0.9);
                f.cash -= t;
                tax_total += t;
            }

            // Spare cash repays loans first, then goes to owners.
            let keep = f.cost * per_dt * 0.12 + value * 0.04;
            let spare = (f.cash - keep).max(0.0) * pay_ease;
            if spare > 0.0 {
                let over = (f.loan - gear * value).max(0.0);
                let back = over.min(spare * 0.5);
                f.loan -= back;
                f.cash -= back;
                if let Some(b) = self.banks.get_mut(f.bank as usize) {
                    b.loans -= back;
                }
                let out = spare - back;
                f.cash -= out;
                if s == COMPUTE {
                    state += out * national;
                    ai_dividends += out * (1.0 - national);
                } else {
                    state += out * owned;
                    dividends += out * (1.0 - owned);
                }
            }
            // An overdraft becomes a loan if the firm still has collateral.
            if f.cash < 0.0 {
                if let Some(b) = self.banks.get_mut(f.bank as usize) {
                    if f.loan - f.cash < 0.7 * value {
                        f.loan -= f.cash;
                        b.loans -= f.cash;
                        f.cash = 0.0;
                    }
                }
            }
            // State firms rarely fail but also rarely improve.
            f.quality += (1.0 - 0.2 * owned - f.quality) * 0.04 * dt + self.rng.normal() * shock;
            f.quality = f.quality.clamp(0.5, 2.2);

            let heir = &mut heirs[w.local[f.region as usize] as usize * NG + s];
            let value = f.capital * pk;
            let broke =
                f.cash < 0.0 && f.age > 1.0 && -f.cash > 0.35 * value + 0.1 * f.cost * per_dt;
            let tiny = f.age > 6.0 && f.capital < least;
            if !broke && !tiny {
                tally.cash += f.cash;
                tally.loans += f.loan;
                tally.capital += f.capital;
                tally.top.add(f.output * p[s]);
                *heir = i;
                i += 1;
                continue;
            }
            // Failed firms leave. Whoever lent to them takes the loss.
            let f = self.firms.swap_remove(i);
            plans.swap_remove(i);
            tally.output[s] -= f.output;
            let loss = f.loan - f.cash;
            match self.banks.get_mut(f.bank as usize) {
                Some(b) => {
                    b.equity -= loss;
                    b.loans -= f.loan;
                }
                None => pool_loss += loss,
            }
            failures += f.loan.max(0.0);
            // Half the equipment is bought by a surviving competitor.
            if let Some(o) = self.firms.get_mut(*heir) {
                o.capital += f.capital * 0.5;
                o.inventory += f.inventory;
                tally.capital += f.capital * 0.5;
            }
        }
        self.tally = tally;
        self.pool -= pool_loss;

        self.treasury += tax_total + state - aid_paid;
        self.flows.taken += tax_total + state;
        self.flows.spent += aid_paid;
        let e = ease(1.5, dt);
        self.flows.profits += (profits / dt - self.flows.profits) * e;
        self.flows.investment += (invested / dt - self.flows.investment) * e;
        self.flows.building += (w.built / dt - self.flows.building) * e;
        self.flows.failures += (failures / dt - self.flows.failures) * e;
        let owners: f64 = regs.iter().map(|r| r.pop[4].n).sum::<f64>();
        let direct = if owners > 0.0 {
            ai_dividends * (cx.ai.concentration + self.rules.on(Ch::AiOwners)).clamp(0.0, 1.0)
        } else {
            0.0
        };
        self.pay_dividends(regs, dividends + ai_dividends - direct, w.tax_reach);
        if owners <= 0.0 {
            return;
        }
        for r in regs.iter_mut() {
            let x = direct * r.pop[4].n / owners;
            let extra = self.extra_top(4) + self.p(P::DividendTax);
            self.pay(&mut r.pop[4], x, extra, w.tax_reach);
        }
        // Importers pass their margin to owners, or draw on them for losses.
        let margin = self.importer_cash * ease(1.0, dt);
        self.importer_cash -= margin;
        for r in regs.iter_mut() {
            let x = margin * r.pop[4].n / owners;
            r.pop[4].money += x;
            r.pop[4].step_income += x.max(0.0);
        }
    }

    fn ai_share(&self, s: usize) -> f64 {
        ai_share_of(&self.automation, s)
    }

    /// Splits a payment by shareholding. The public fund pays its part equally per person.
    fn pay_dividends(&mut self, regs: &mut [Region], amount: f64, reach: f64) {
        let held: f64 = regs.iter().flat_map(|r| &r.pop).map(|q| q.equity).sum();
        let total = held + self.fund_equity;
        let people: f64 = regs.iter().map(Region::people).sum::<f64>();
        if people <= 0.0 {
            self.pool += amount;
            return;
        }
        if total <= 0.0 {
            for r in regs.iter_mut() {
                for c in 0..NC {
                    let x = amount * r.pop[c].n / people;
                    self.pay(&mut r.pop[c], x, 0.0, reach);
                }
            }
            return;
        }
        let public = amount * self.fund_equity / total / people;
        for r in regs.iter_mut() {
            for c in 0..NC {
                let q = r.pop[c];
                let extra = self.extra_top(c) + self.p(P::DividendTax);
                self.pay(
                    &mut r.pop[c],
                    amount * q.equity / total + public * q.n,
                    extra,
                    reach,
                );
            }
        }
    }

    /// Savers fund new firms and top up profitable ones.
    fn enter_firms(&mut self, regs: &[Region], w: &Work, cx: &Ctx) {
        let dt = cx.dt;
        let quota = cx.quota[self.id as usize].max(NG);
        let pk = self.price[MACHINE];
        let mood = 1.0 - w.modern * (1.0 - self.mood);
        let ready = self.pool.max(0.0) * ease(1.5 * mood, dt);
        let total_k = self.tally.capital;
        self.typical_capital = total_k / self.firms.len().max(1) as f64;

        let mut have = [0usize; NG];
        for f in &self.firms {
            have[f.sector as usize] += 1;
        }
        let missing: Vec<usize> = (0..NG).filter(|&s| w.avail[s] && have[s] < 2).collect();
        let gap = quota.saturating_sub(self.firms.len());
        let mut slots = ((quota as f64 * 0.12 * self.rules.times(Ch::Entry) * dt + self.rng.f())
            as usize
            + gap / 6)
            .min(gap);
        slots = slots.max(missing.len()).min(400);
        let entry = if slots > 0 { ready * 0.4 } else { 0.0 };
        if entry > 0.0 && slots > 0 && !regs.is_empty() {
            // Rank openings by expected return, with some noise for imperfect information.
            let mut open: Vec<(f64, u16, u8)> = Vec::with_capacity(regs.len() * NG);
            for (ri, r) in regs.iter().enumerate() {
                if r.people() < 500.0 {
                    continue;
                }
                for s in 0..NG {
                    if w.avail[s] {
                        let (gain, base, power) = w.returns[ri][s];
                        let score = gain * base.powf(power) * (0.25 * self.rng.normal()).exp();
                        open.push((score, r.id, s as u8));
                    }
                }
            }
            let mut chosen: Vec<(u16, u8)> = Vec::with_capacity(slots);
            for s in missing {
                let best = open.iter().filter(|o| o.2 == s as u8);
                if let Some(o) = best.max_by(|a, b| a.0.total_cmp(&b.0)) {
                    chosen.push((o.1, o.2));
                }
            }
            // Founders pick any of the best fifth.
            let top = (open.len() / 5).max(1).min(open.len());
            if top < open.len() {
                open.select_nth_unstable_by(top - 1, |a, b| b.0.total_cmp(&a.0));
            }
            while chosen.len() < slots && top > 0 {
                let o = open[self.rng.below(top)];
                chosen.push((o.1, o.2));
            }
            let each = entry / chosen.len().max(1) as f64;
            for (region, sector) in chosen {
                self.pool -= each;
                let bank = if self.banks.is_empty() {
                    u8::MAX
                } else {
                    self.rng.below(self.banks.len()) as u8
                };
                let quality = (1.0 + 0.12 * self.rng.normal()).clamp(0.6, 1.6);
                // Without a tool market, founders make their first tools by hand.
                let handmade = (1.0 - self.fill[MACHINE]).max(0.0) * 0.8 * each / pk;
                self.tally.capital += handmade;
                self.tally.cash += each;
                self.firms.push(Firm {
                    region,
                    sector,
                    bank,
                    capital: handmade,
                    labor: 0.0,
                    inventory: 0.0,
                    cash: each,
                    loan: 0.0,
                    quality,
                    profit_rate: 0.15,
                    age: 0.0,
                    output: 0.0,
                    cost: 0.0,
                });
            }
        }

        let weight = |f: &Firm| f.capital * pk * (f.profit_rate - 0.05).clamp(0.0, 0.3);
        let total: f64 = self.firms.iter().map(weight).sum();
        let inject = (ready - entry).min(total * dt);
        if inject > 0.0 && total > 0.0 {
            self.tally.cash += inject;
            for f in &mut self.firms {
                f.cash += inject * weight(f) / total;
            }
            self.pool -= inject;
        }

        // Antitrust splits firms that dominate a sector.
        let trust = self.p(P::Antitrust);
        if trust > 0.0 && self.firms.len() < quota * 2 {
            let out = self.tally.output;
            for i in 0..self.firms.len() {
                let f = self.firms[i];
                let share = f.output / out[f.sector as usize].max(1e-9);
                if have[f.sector as usize] > 4 && share > 0.35 && self.rng.event(trust * 0.5, dt) {
                    let h = &mut self.firms[i];
                    h.capital *= 0.5;
                    h.labor *= 0.5;
                    h.inventory *= 0.5;
                    h.cash *= 0.5;
                    h.loan *= 0.5;
                    h.output *= 0.5;
                    h.cost *= 0.5;
                    let twin = *h;
                    self.firms.push(twin);
                }
            }
        }
    }

    fn run_banks(&mut self, regs: &mut [Region], reach: f64, dt: f64) {
        // A lender of last resort calms panics. Without one they burn out slowly.
        let lender = self.p(P::CentralBank);
        let insured = self.p(P::DepositInsurance);
        self.panic *= (-(0.5 + 1.5 * lender) * dt).exp();
        let home_debt: f64 = self.home_debt.iter().sum();
        if !has(self.tech, T::Banking) {
            return;
        }
        let gdp = self.flows.gdp.max(1.0);
        // New banks open when there is money to start them.
        let equity: f64 = self.banks.iter().map(|b| b.equity.max(0.0)).sum();
        if self.banks.len() < 6 && self.pool > 0.0 && (self.banks.len() < 2 || equity < 0.06 * gdp)
        {
            let x = (self.pool * 0.3).min(0.01 * gdp);
            self.pool -= x;
            self.banks.push(Bank {
                equity: x,
                ..Default::default()
            });
            let n = self.banks.len();
            for f in &mut self.firms {
                if f.bank == u8::MAX {
                    f.bank = (f.region as usize % n) as u8;
                }
            }
        }
        let bailout = self.p(P::Bailouts);
        let rule = self.p(P::BankCapital).max(0.03);
        let w_m = modernity(self.tech).max(0.15);
        let mut payout = 0.0;
        let mut haircut = 0.0;
        let mut holes = vec![0.0; self.banks.len()];
        for i in 0..self.banks.len() {
            let mut b = self.banks[i];
            if b.equity < 0.0 {
                let hole = -b.equity + 0.03 * b.loans;
                // Guaranteed deposits must be paid out even when the bank itself is not rescued.
                let state = hole * (bailout + (1.0 - bailout) * insured);
                self.treasury -= state;
                self.flows.spent += state;
                b.equity += state;
                let left = (hole - state).max(0.0);
                haircut += left;
                holes[i] = left;
                self.panic =
                    (self.panic + 0.5 * (1.0 - 0.6 * bailout) * (1.0 - 0.5 * insured)).min(1.0);
                self.flows.defaults += 1.0;
            } else {
                let homes = home_debt * b.equity / equity.max(1e-9);
                let safe = ((b.loans + homes) * rule * 1.3 + b.bonds * 0.04).max(0.012 * gdp * w_m);
                let out = (b.equity - safe).max(0.0) * ease(0.95, dt);
                b.equity -= out;
                payout += out;
            }
            self.banks[i] = b;
        }
        if haircut > 0.0 {
            // Depositors lose money in proportion to what they hold.
            let positive: f64 = regs
                .iter()
                .flat_map(|r| &r.pop)
                .map(|q| q.money.max(0.0))
                .sum();
            // Depositors cannot lose more than part of what they have. What is left stays as a hole
            // that the bank must earn back.
            let cut = (haircut / positive.max(1e-9)).min(0.15);
            let share = cut * positive / haircut;
            for (b, hole) in self.banks.iter_mut().zip(&holes) {
                b.equity += hole * share;
            }
            for r in regs.iter_mut() {
                for q in &mut r.pop {
                    q.money -= q.money.max(0.0) * cut;
                }
            }
        }
        // Half goes to shareholders and half to depositors as interest.
        let half = payout * 0.5;
        self.pay_dividends(regs, half, reach);
        let deposits: f64 = regs
            .iter()
            .flat_map(|r| &r.pop)
            .map(|q| q.money.max(0.0))
            .sum();
        if deposits <= 0.0 {
            self.pool += half;
            return;
        }
        for q in regs.iter_mut().flat_map(|r| &mut r.pop) {
            let x = half * q.money.max(0.0) / deposits;
            q.money += x;
            q.step_income += x;
        }
    }

    /// Base money: commodity credit, metal, a fixed rule or a central bank, or a mix of these.
    fn run_money(&mut self, regs: &mut [Region], dt: f64) {
        let people: f64 = regs.iter().map(Region::people).sum::<f64>().max(1.0);
        let squeeze = self.shock(ShockKind::TightMoney);
        if squeeze > 0.0 {
            let x = (self.base_money.max(0.0) * 6.4 * squeeze * dt).min(self.pool.max(0.0) * 0.5);
            self.pool -= x;
            self.base_money -= x;
        }
        let bank = self.p(P::CentralBank);
        let fiat = self.fiat();

        // Interest rates: lending conditions set them alone, or a central bank leans against them.
        let lent: f64 =
            self.banks.iter().map(|b| b.loans).sum::<f64>() + self.home_debt.iter().sum::<f64>();
        let rule = self.p(P::BankCapital).max(0.03);
        let room: f64 = self.banks.iter().map(|b| b.equity.max(0.0) / rule).sum();
        let used = if room > 0.0 { lent / room } else { 0.5 };
        // Lenders ask for expected inflation on top, once money is no longer metal.
        let eroded = if fiat {
            (self.inflation - 0.02).clamp(-0.03, 0.5)
        } else {
            0.0
        };
        let market = 0.045 + eroded + 0.06 * (used - 0.6).clamp(-0.3, 1.5);
        let target = self.p(P::InflationTarget) + self.rules.on(Ch::InflationDrift);
        let gap = self.inflation - target;
        let slack = {
            let l: f64 = regs.iter().flat_map(|r| r.labor).sum();
            // Below this many people between jobs, wages take off.
            let least = 0.046 * modernity(self.tech);
            self.flows.jobless / l.max(1.0) - self.usual_jobless.max(least)
        };
        // Under political pressure it lets real rates fall when prices rise.
        let pressed = self.p(P::FedPressure) - crate::local::now(P::FedPressure);
        let firm = if gap > 0.0 { 0.5 - 1.5 * pressed } else { 0.5 };
        let steered =
            (0.012 + self.inflation + firm * gap - slack.clamp(-0.02, 0.2)).clamp(0.0, 0.6);
        // A central bank tightens through its rate, by four points for a shock of 10%.
        let steered = steered + 0.4 * squeeze;
        let grip = self.rate_grip();
        let rate = market + (steered - market) * grip;
        self.policy_rate += (rate - self.policy_rate) * ease(1.5, dt);

        if fiat {
            let stock = self.money_with(regs, self.tally.cash).max(1.0);
            // Money has to grow with output, so the bank watches how fast that usually grows. It does
            // not take a slump for a new normal.
            let real = self.flows.real_gdp;
            if self.seen_output > 0.0 && dt > 0.0 && slack < 0.01 {
                let rate = (real / self.seen_output).max(1e-3).ln() / dt;
                self.usual_growth += (rate.clamp(-0.1, 0.1) - self.usual_growth) * ease(0.15, dt);
            }
            self.seen_output = real;
            let trend = self.usual_growth.clamp(0.0, 0.05);
            // Without a central bank the supply grows by a fixed rule.
            let steady = 0.03;
            let active = (target + trend
                - self.guess.of(G::MoneyGap) * gap * (1.0 - self.guess.of(G::Tolerance) * pressed)
                + self.guess.of(G::MoneySlack) * slack.clamp(0.0, 0.1))
            .clamp(-0.06, 0.12);
            // Loans and bonds bought by banks create money too, so a central bank makes room for
            // them or fills the gap when they shrink.
            let bonds: f64 = self.banks.iter().map(|b| b.bonds).sum();
            let made = lent + bonds - self.credit_seen;
            // In a slump it lets much of the new money through. Near full employment it takes
            // back nearly all of it. Money that disappears is always replaced.
            let offset = if made > 0.0 {
                (0.89 - self.guess.of(G::LetThrough) * slack.max(0.0)).max(0.0)
            } else {
                0.89
            };
            let x = (self.base_money.max(0.0) * steady * (1.0 - bank) + stock * active * bank) * dt
                - made * offset * bank;
            self.issue(regs, x);
        } else if has(self.tech, T::Currency) {
            // Mining and minting speed up when money is scarce and prices are low.
            let rich: f64 = regs.iter().map(|r| r.precious).sum::<f64>();
            let scarce = (1.0 / self.price_index.max(0.02)).clamp(0.1, 10.0);
            let x = self.base_money.max(people * 0.05)
                * (0.007 * (0.3 + (rich / regs.len() as f64).min(2.0)) * scarce - 0.002)
                * dt;
            self.issue(regs, x);
        } else {
            // Grain, shells and mutual credit expand and shrink with the population.
            let x = (people * 0.7 - self.base_money) * ease(0.1, dt);
            for r in regs.iter_mut() {
                for q in &mut r.pop {
                    let y = (x * q.n / people).max(-q.money.max(0.0) * 0.5);
                    q.money += y;
                    self.base_money += y;
                }
            }
        }
        // Central banks can run an economy on very little cash. A nation that gives one up needs
        // real reserves, which the state gets by handing over its bonds.
        let bare = 0.06 * self.flows.gdp - self.base_money;
        if self.rate_grip() < 0.5 && bare > 0.0 && has(self.tech, T::Banking) {
            self.buy_bonds(regs, bare * ease(1.0, dt), true);
        }
        let buy = self.p(P::Qe) * self.flows.gdp * dt;
        if buy > 0.0 {
            self.buy_bonds(regs, buy, true);
        }
        self.credit_seen = lent + self.banks.iter().map(|b| b.bonds).sum::<f64>();
    }

    /// Adds or removes base money. New money buys public debt first, the rest goes to the state.
    fn issue(&mut self, regs: &mut [Region], x: f64) {
        if x <= 0.0 {
            // Money is withdrawn by selling bonds the central bank holds, or from state reserves.
            // Once those are gone, a modern central bank borrows money back and pays interest on it,
            // which shows up as a debt of its own.
            let own = if self.fiat() {
                1.5 * self.flows.gdp * self.rate_grip()
            } else {
                0.0
            };
            let most = (self.debt_central + own).max(0.0);
            let sell = (-x).min(most).min(self.pool.max(0.0) * 0.5);
            self.pool -= sell;
            self.debt_central -= sell;
            self.debt_public += sell;
            self.base_money -= sell;
            let rest = -x - sell;
            if self.treasury > rest {
                self.base_money -= rest;
                self.treasury -= rest;
            }
            return;
        }
        let rest = x - self.buy_bonds(regs, x, false);
        self.base_money += rest;
        self.treasury += rest;
        // Coins are income for the state. Central bank money is a loan to it.
        if self.fiat() {
            self.debt_central += rest;
        }
    }

    /// The central bank buys public debt from savers and banks. Returns the amount bought.
    ///
    /// In large programs the sellers are funds that look for other assets, so the money stays in
    /// `savings`. In normal operations it ends up with households.
    fn buy_bonds(&mut self, regs: &mut [Region], amount: f64, savings: bool) -> f64 {
        let held: f64 = self.debt_public + self.banks.iter().map(|b| b.bonds).sum::<f64>();
        let x = amount.min(held * 0.5);
        if x <= 0.0 {
            return 0.0;
        }
        let k = x / held;
        let public = self.debt_public * k;
        self.debt_public -= public;
        if savings {
            self.pool += public;
        } else {
            self.repay_savers(regs, public);
        }
        // Banks swap bonds for reserves, which changes no one else's money.
        for b in &mut self.banks {
            b.bonds -= b.bonds * k;
        }
        self.debt_central += x;
        self.base_money += x;
        x
    }

    fn finish(&mut self, regs: &mut [Region], w: &Work, dt: f64) {
        let e = ease(2.0, dt);
        let state_pay =
            self.soldiers * regs.iter().map(|r| r.wage[0]).sum::<f64>() / regs.len().max(1) as f64;
        let output = w.value_added / dt + state_pay;
        self.flows.gdp += (output - self.flows.gdp) * e;
        self.flows.wages += (w.wage_bill / dt - self.flows.wages) * e;
        self.flows.defaults *= (-0.5 * dt).exp();
        let index = |p: &[f64; NG]| {
            let heat = if w.avail[ENERGY] { p[ENERGY] } else { p[WOOD] };
            (0.35 * p[FOOD].ln() + 0.08 * heat.ln() + 0.30 * p[MANUF].ln() + 0.27 * p[SERVICE].ln())
                .exp()
        };
        let now = index(&self.price);
        let rate = ((now / self.price_index).ln() / dt).clamp(-2.0, 5.0);
        // The heating good changes when coal arrives, which would look like an inflation jump.
        self.inflation += (rate - self.inflation) * ease(1.0, dt);
        // Weights by what is made now, so swings between consumer goods and the rest do not look
        // like changes in output. They are valued halfway between old and new prices. At old prices
        // alone every fall would weigh more than the rise before it, and the level would sink.
        let mut made = w.sector_added.map(|x| x.max(0.0));
        made[FOOD] += (w.value_added - w.sector_added.iter().sum::<f64>()).max(0.0);
        for ((m, new), old) in made.iter_mut().zip(self.price).zip(self.plan_price) {
            *m *= (new / old).sqrt();
        }
        let all: f64 = made.iter().sum::<f64>().max(1e-9);
        let drift: f64 = (0..NG)
            .map(|g| made[g] / all * (self.price[g] / self.plan_price[g]).ln())
            .sum();
        let back = (now / self.deflator).ln() * ease(0.15 + 0.6 * (1.0 - modernity(self.tech)), dt);
        self.deflator *= (drift + back).clamp(-0.7, 0.7).exp();
        self.price_index = now;
        self.flows.real_gdp += (output / self.deflator - self.flows.real_gdp) * e;
        self.plan_price = self.price;
        let units: f64 = self.fund_equity
            + regs
                .iter()
                .flat_map(|r| &r.pop)
                .map(|q| q.equity)
                .sum::<f64>();
        let value = self.pool.max(0.0) + self.tally.capital * self.price[MACHINE];
        if units > 0.0 && value > 0.0 {
            self.share_price = value / units;
            // Long runs of gains or losses would push unit prices out of numeric range.
            if !(1e-3..1e3).contains(&self.share_price) {
                for q in regs.iter_mut().flat_map(|r| &mut r.pop) {
                    q.equity *= self.share_price;
                }
                self.fund_equity *= self.share_price;
                self.share_price = 1.0;
            }
        }
    }
}

fn ai_share_of(auto: &[[f64; NW]; NG], s: usize) -> f64 {
    let m = &MIX_NEW[s];
    (0..NW).map(|c| m[c] * auto[s][c]).sum()
}
