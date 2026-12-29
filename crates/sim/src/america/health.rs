//! Who pays for health care, what it costs, and how hospitals and insurers fare.

use crate::local::{Local, FIRST_YEAR};
use crate::policy::P;
use crate::rules::Ch;
use crate::types::*;
use serde::{Deserialize, Serialize};

/// Share of people by main insurance. Census counts for 2024, with overlaps counted once.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Cover {
    pub job: f64,
    pub own: f64,
    pub medicaid: f64,
    pub medicare: f64,
    pub other: f64,
    pub none: f64,
}

const COVER: Cover = Cover {
    job: 0.485,
    own: 0.070,
    medicaid: 0.166,
    medicare: 0.189,
    other: 0.010,
    none: 0.080,
};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Health {
    pub cover: Cover,
    /// All health spending as a share of GDP.
    pub spending: f64,
    /// Prices of care next to other prices, 2025 = 1.
    pub prices: f64,
    /// Premium for insurance through work next to pay, 2025 = 1.
    pub premium: f64,
    /// Yearly surplus of hospitals as a share of their income.
    pub margin: f64,
    /// Share of the hospitals of 2025 that are still open.
    pub hospitals: f64,
    /// Drugs as a share of health spending.
    pub drugs: f64,
}

impl Default for Health {
    fn default() -> Self {
        Self {
            cover: COVER,
            spending: 0.18,
            prices: 1.0,
            premium: 1.0,
            margin: 0.05,
            hospitals: 1.0,
            drugs: 0.09,
        }
    }
}

impl Nation {
    pub(crate) fn run_health(&mut self, l: &mut Local, jobless: f64, year: f64, dt: f64) {
        let felt = |p: P| self.rules.felt(p);
        let slump = (jobless - self.usual_jobless).clamp(-0.02, 0.2);
        // The law of 2025 and the end of extra premium aid take coverage away until about 2034.
        let law = ((year - 2026.0) / 8.0).clamp(0.0, 1.0);
        let extra_old = l.cohorts.near_old(self.p(P::MedicareAge));
        let later = (self.p(P::MedicareAge) - 65.0).max(0.0) * 0.011;
        let medicare = (0.92 * l.cohorts.old() + 0.0197 + 0.95 * extra_old - later).clamp(0.0, 1.0);
        let rest = (1.0 - medicare) / (1.0 - COVER.medicare);
        let mut c = Cover {
            medicare,
            other: COVER.other * rest,
            medicaid: (COVER.medicaid + 0.06 * felt(P::MedicaidReach) - 0.02 * felt(P::WorkTests)
                + 0.45 * slump
                - 0.022 * law)
                .max(0.0)
                * rest,
            own: (COVER.own + 6.0 * felt(P::InsuranceAid) + 0.15 * slump - 0.010 * law).max(0.0)
                * rest,
            job: (COVER.job * (1.0 + 0.15 * felt(P::EmployerBreak)) - 0.8 * slump).max(0.0) * rest,
            none: 0.0,
        };
        let public = self.p(P::PublicInsurance).clamp(0.0, 1.0);
        c.medicaid += public * (c.own + c.job);
        c.own *= 1.0 - public;
        c.job *= 1.0 - public;
        let known = c.medicare + c.other + c.medicaid + c.own + c.job;
        let duty = (1.0 - 0.3 * felt(P::CoverageMandate)).max(0.0) * (1.0 - public);
        c.none = (1.0 - known).max(0.0) * duty;
        // Whoever obeys the duty to insure buys a plan, and shares must add up to one.
        c.own += 1.0 - known - c.none;
        let e = ease(1.5, dt);
        let was = l.health.cover;
        let step = |old: f64, new: f64| old + (new - old) * e;
        let h = &mut l.health;
        h.cover = Cover {
            job: step(was.job, c.job),
            own: step(was.own, c.own),
            medicaid: step(was.medicaid, c.medicaid),
            medicare: step(was.medicare, c.medicare),
            other: step(was.other, c.other),
            none: step(was.none, c.none),
        };

        // Prices of care rise faster than others. Caps, rivals and lower drug prices slow them.
        let cap = -0.12 * felt(P::HospitalPrices)
            - 0.03 * felt(P::HospitalMergers)
            - 0.03 * felt(P::DrugPrices)
            - 0.02 * felt(P::InsurerLimits);
        let trend = 0.006 * (year - FIRST_YEAR).clamp(0.0, 40.0);
        h.prices += ((trend + cap).exp() - h.prices) * ease(0.5, dt);
        // People over 65 use about three times as much care as the rest.
        let need = (1.0 + 2.0 * l.cohorts.old()) / (1.0 + 2.0 * 0.184);
        let insured = 1.0 - 0.5 * (h.cover.none - COVER.none);
        let goal = 0.18 * h.prices * need * insured * (1.0 + 0.0012 * (year - FIRST_YEAR));
        h.spending += (goal - h.spending) * ease(1.0, dt);
        h.drugs =
            0.09 * (1.0 - 0.25 * felt(P::DrugPrices)) + 0.0006 * (year - FIRST_YEAR).min(25.0);
        h.premium = h.prices * (1.0 + 0.4 * (h.cover.none - COVER.none).max(0.0));
        // Medicaid pays below cost and people without insurance often pay nothing.
        let margin = 0.05
            - 0.7 * (h.cover.none - COVER.none)
            - 0.15 * (h.cover.medicaid - COVER.medicaid)
            - 0.15 * felt(P::HospitalPrices);
        h.margin += (margin - h.margin) * ease(1.0, dt);
        h.hospitals *= (-(0.03 - h.margin).max(0.0) * 0.5 * dt).exp();

        // The rules table already counts deaths from the rules it knows. This is the rest: loss of
        // insurance in slumps, and closed hospitals. One in 830 people without insurance dies of it.
        let bare = 0.2 * slump - 0.3 * felt(P::CoverageMandate) * COVER.none - 0.3 * extra_old;
        let closed = 1.0 - h.hospitals;
        let deaths = 342_000.0 * (bare / 830.0) + 40.0 * closed;
        // Rising premiums eat raises.
        let squeeze = -0.004 * (h.premium.max(0.1).ln() - 0.006 * (year - FIRST_YEAR).min(40.0));
        // Medicare for people near 65 costs about half as much each as for older ones.
        let price = self.p(P::ElderCare) * 0.5;
        let bill = price * (extra_old - later) * 0.6;
        l.push(Ch::Deaths, deaths);
        l.push(Ch::LowPay, squeeze);
        l.push(Ch::HealthBill, bill);
    }
}
