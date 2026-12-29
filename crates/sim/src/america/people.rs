//! Americans by age, sex and origin, and what they owe for college.

use crate::local::Local;
use crate::policy::P;
use crate::rules::{rule_of, Ch};
use crate::types::*;
use serde::{Deserialize, Serialize};

/// Single years of age. The last one is everybody of 100 and over.
pub const AGES: usize = 101;
/// Five-year groups in the tables below. The last one is everybody of 85 and over.
const FIVES: usize = 18;

/// People in 2025 in millions. Rounded from Census estimates and scaled to 62.9 million people
/// over 65 among 341.8 million.
const START: [f64; FIVES] = [
    18.5, 20.0, 21.0, 22.2, 22.7, 22.6, 24.2, 23.1, 22.5, 20.0, 20.8, 20.4, 21.3, 19.9, 16.3, 12.4,
    7.4, 6.9,
];
/// Deaths per person per year, from recent life tables.
const DEATHS: [f64; FIVES] = [
    0.0012, 0.0001, 0.00015, 0.0006, 0.0010, 0.0013, 0.0017, 0.0021, 0.0026, 0.0036, 0.0051,
    0.0077, 0.0117, 0.0165, 0.0245, 0.039, 0.067, 0.148,
];
/// Births per woman per year, from the age of 15. They add up to 1.6 children.
const BIRTHS: [f64; 6] = [0.013, 0.055, 0.090, 0.095, 0.055, 0.012];
/// Share of men and women who work or look for work, by age from 15.
const MEN: [f64; 14] = [
    0.36, 0.73, 0.88, 0.91, 0.915, 0.91, 0.90, 0.87, 0.79, 0.63, 0.39, 0.23, 0.13, 0.05,
];
const WOMEN: [f64; 14] = [
    0.37, 0.70, 0.79, 0.78, 0.775, 0.78, 0.785, 0.76, 0.68, 0.52, 0.30, 0.16, 0.08, 0.03,
];
/// Ages of migrants, as shares.
const COMING: [f64; FIVES] = [
    0.05, 0.06, 0.06, 0.09, 0.15, 0.16, 0.13, 0.10, 0.07, 0.04, 0.03, 0.02, 0.02, 0.01, 0.01, 0.0,
    0.0, 0.0,
];

/// Who workers are. Shares of each group in the four occupations are rough readings of the
/// Labor Department's table of jobs by sex and origin.
pub struct Group {
    pub name: &'static str,
    jobs: [f64; NW],
    /// Median weekly pay next to the reference group: men for women, white workers for the rest.
    pay: f64,
    against: usize,
    /// Unemployment next to the national rate.
    idle: f64,
}

#[rustfmt::skip]
pub const GROUPS: [Group; 6] = [
    Group { name: "Men", jobs: [0.31, 0.44, 0.07, 0.18], pay: 1.0, against: 0, idle: 1.03 },
    Group { name: "Women", jobs: [0.30, 0.12, 0.33, 0.25], pay: 0.821, against: 0, idle: 0.97 },
    Group { name: "White", jobs: [0.27, 0.30, 0.19, 0.24], pay: 1.0, against: 2, idle: 0.88 },
    Group { name: "Black", jobs: [0.38, 0.28, 0.21, 0.13], pay: 0.81, against: 2, idle: 1.75 },
    Group { name: "Hispanic", jobs: [0.42, 0.34, 0.15, 0.09], pay: 0.77, against: 2, idle: 1.20 },
    Group { name: "Asian", jobs: [0.22, 0.17, 0.16, 0.45], pay: 1.27, against: 2, idle: 0.90 },
];

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Cohorts {
    /// People by year of age, in millions.
    pub age: Vec<f64>,
    /// Children per woman.
    pub fertility: f64,
    /// Share of all people who would work at the habits of 2025, next to 2025.
    pub workers: f64,
    first: f64,
    /// Risks of death next to 2025.
    health: f64,
    /// Student loans as a share of GDP.
    pub student_debt: f64,
    /// Median pay next to the reference group, by group.
    pub pay: [f64; GROUPS.len()],
    pub jobless: [f64; GROUPS.len()],
    /// Part of the pay gap that jobs do not explain, fixed when the projection begins.
    rest: [f64; GROUPS.len()],
}

impl Default for Cohorts {
    fn default() -> Self {
        Self {
            age: start(),
            fertility: 1.6,
            workers: 1.0,
            first: willing(&start()),
            health: 1.0,
            student_debt: 0.061,
            pay: GROUPS.each_ref().map(|g| g.pay),
            jobless: GROUPS.each_ref().map(|g| 0.043 * g.idle),
            rest: [0.0; GROUPS.len()],
        }
    }
}

/// Spreads the five-year groups over single years.
fn start() -> Vec<f64> {
    (0..AGES)
        .map(|i| {
            if i < 85 {
                START[i / 5] / 5.0
            } else {
                // Each year past 85 has about 15% fewer people than the one before.
                START[FIVES - 1] * 0.15 * 0.85f64.powi(i as i32 - 85) / (1.0 - 0.85f64.powi(16))
            }
        })
        .collect()
}

/// Yearly risk of death at one age in 2025.
fn risk(age: usize) -> f64 {
    if age < 20 {
        return DEATHS[age / 5];
    }
    if age >= 82 {
        // Risk grows by about a tenth with every year of age.
        return (DEATHS[16] * 1.10f64.powi(age as i32 - 82)).min(0.5);
    }
    let x = (age as f64 - 2.0) / 5.0;
    let i = x as usize;
    let t = x - i as f64;
    (DEATHS[i].ln() * (1.0 - t) + DEATHS[(i + 1).min(16)].ln() * t).exp()
}

fn willing(age: &[f64]) -> f64 {
    age.iter()
        .enumerate()
        .skip(15)
        .map(|(i, n)| {
            let k = (i / 5 - 3).min(13);
            n * 0.5 * (MEN[k] + WOMEN[k])
        })
        .sum::<f64>()
        / age.iter().sum::<f64>()
}

impl Cohorts {
    pub fn all(&self) -> f64 {
        self.age.iter().sum()
    }

    /// Years a newborn lives at today's risks.
    pub fn life(&self, long_life: f64) -> f64 {
        let spare = self.health * (1.0 - 0.6 * long_life).max(0.2);
        let (mut alive, mut years) = (1.0, 0.0);
        for i in 0..AGES + 20 {
            years += alive;
            alive *= (-risk(i.min(AGES - 1)) * spare).exp();
        }
        years - 0.5
    }

    fn share(&self, from: usize, to: usize) -> f64 {
        self.age[from..to].iter().sum::<f64>() / self.all()
    }

    pub fn old(&self) -> f64 {
        self.share(65, AGES)
    }

    /// People under 20 as a share of all.
    pub fn young(&self) -> f64 {
        self.share(0, 20)
    }

    /// People from `from` years up to 65 as a share of all, for a lower age of Medicare.
    pub fn near_old(&self, from: f64) -> f64 {
        (0..65)
            .map(|i| self.age[i] * (i as f64 + 1.0 - from).clamp(0.0, 1.0))
            .sum::<f64>()
            / self.all()
    }

    /// Lets everybody age. `births` scales fertility, `deaths` is extra deaths per person, `come`
    /// is net migration per person. Returns yearly births and deaths per person.
    pub fn live(
        &mut self,
        births: f64,
        deaths: f64,
        long_life: f64,
        come: f64,
        dt: f64,
    ) -> (f64, f64) {
        let all = self.all();
        let born: f64 = (15..45)
            .map(|i| self.age[i] * 0.5 * BIRTHS[i / 5 - 3])
            .sum::<f64>()
            * births;
        self.fertility = 1.6 * births;
        // Risks of death fall by 0.7% a year, as in official projections.
        self.health *= (-0.007 * dt).exp();
        let spare = self.health * (1.0 - 0.6 * long_life).max(0.2);
        let base: f64 = (0..AGES).map(|i| self.age[i] * risk(i)).sum();
        let extra = deaths * all / base;
        let (mut dead, mut up) = (0.0, born);
        for i in 0..AGES {
            let here = self.age[i];
            let gone = here * risk(i) * (spare + extra).max(0.0);
            dead += gone;
            let older = if i + 1 < AGES { here } else { 0.0 };
            let new = come * all * COMING[(i / 5).min(FIVES - 1)] / 5.0;
            self.age[i] = (here + (new + up - gone - older) * dt).max(0.0);
            up = older;
        }
        self.workers = willing(&self.age) / self.first;
        (born / all, dead / all)
    }
}

impl Nation {
    /// Student loans, and pay and jobs by sex and origin.
    pub(crate) fn run_groups(&mut self, l: &mut Local, regs: &[Region], jobless: f64, dt: f64) {
        let c = &mut l.cohorts;
        let pay = self.p(P::StudentPayments);
        let relief = self.p(P::DebtRelief) - rule_of(P::DebtRelief).map_or(0.0, |r| r.now);
        let aid = self.rules.felt(P::CollegeAid);
        let lent = 0.0038 * (1.0 - 150.0 * aid).clamp(0.0, 3.0);
        let paid = 0.043 * c.student_debt * pay;
        let shrink = (self.inflation + 0.018).clamp(-0.02, 0.15) * c.student_debt;
        c.student_debt += (lent + 0.0012 - paid - shrink) * dt - 0.0054 * relief * dt;
        c.student_debt = c.student_debt.max(0.0);
        // Loans are cash from the state now and payments to it later.
        let net = (paid - 0.0026) - (lent - 0.0038);

        let wage: [f64; NW] = std::array::from_fn(|k| {
            let n: f64 = regs.iter().map(|r| r.employed[k]).sum();
            regs.iter().map(|r| r.employed[k] * r.wage[k]).sum::<f64>() / n.max(1.0)
        });
        let idle: [f64; NW] = std::array::from_fn(|k| {
            let n: f64 = regs.iter().map(|r| r.labor[k]).sum();
            let e: f64 = regs.iter().map(|r| r.employed[k]).sum();
            (1.0 - e / n.max(1.0)).max(0.0)
        });
        let mean = |x: &[f64; NW], g: &Group| -> f64 { (0..NW).map(|k| g.jobs[k] * x[k]).sum() };
        let work = [0.30, 0.29, 0.20, 0.21];
        let all_idle: f64 = (0..NW).map(|k| work[k] * idle[k]).sum::<f64>().max(1e-4);
        let fair = self.rules.felt(P::EqualPay);
        for (i, g) in GROUPS.iter().enumerate() {
            let jobs = (mean(&wage, g) / mean(&wage, &GROUPS[g.against]).max(1e-9)).ln();
            if c.rest[i] == 0.0 && g.against != i {
                c.rest[i] = g.pay.ln() - jobs;
            }
            let rest = c.rest[i] * (1.0 - 0.25 * fair);
            c.pay[i] = (jobs + rest).exp();
            // Slumps in the kinds of work a group does hit it harder than others.
            let own = (mean(&idle, g) / all_idle).clamp(0.5, 2.0).powf(0.5);
            c.jobless[i] += (jobless * g.idle * own - c.jobless[i]) * ease(3.0, dt);
        }
        l.push(Ch::Fee, net.clamp(-0.01, 0.01));
    }
}
