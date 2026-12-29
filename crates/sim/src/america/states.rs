//! Budgets of state and city governments, one for each group of states.
//!
//! The nation keeps one treasury, so the books stay simple. States decide how much of the public
//! schools, roads and health care they can afford and which extra taxes they ask for.

use crate::local::{Local, NA};
use crate::policy::P;
use crate::rules::{rule_of, Ch};
use crate::types::*;
use serde::{Deserialize, Serialize};

/// Taxes, fees and tuition that states and cities raise themselves, as a share of GDP.
const OWN: f64 = 0.107;
/// Part of public education, infrastructure and health that states and cities run.
pub const RUN_BY_STATES: f64 = 0.80;

struct Budget {
    /// Own taxes next to the national mean.
    tax: f64,
    /// Federal grants per person next to the national mean.
    grants: f64,
    /// How hard a slump hits revenue. Taxes on top incomes and oil swing most.
    swing: f64,
    /// Savings as a share of spending in 2025.
    saved: f64,
    /// Lowest legal wage in 2026, in dollars, averaged over the group by people.
    wage: f64,
}

/// In the order of the groups in [`crate::local`]. Tax and grant levels are rough averages of
/// Census state finances, minimum wages come from the Labor Department.
#[rustfmt::skip]
const BUDGETS: [Budget; NA] = [
    Budget { tax: 1.18, grants: 1.10, swing: 1.5, saved: 0.12, wage: 16.9 },
    Budget { tax: 1.02, grants: 1.10, swing: 0.9, saved: 0.08, wage: 16.4 },
    Budget { tax: 0.95, grants: 1.00, swing: 1.0, saved: 0.15, wage: 13.2 },
    Budget { tax: 0.97, grants: 0.95, swing: 1.0, saved: 0.18, wage: 11.4 },
    Budget { tax: 0.86, grants: 0.80, swing: 1.1, saved: 0.20, wage: 7.25 },
    Budget { tax: 0.99, grants: 1.00, swing: 1.0, saved: 0.11, wage: 11.6 },
    Budget { tax: 0.86, grants: 0.95, swing: 0.8, saved: 0.13, wage: 9.8 },
    Budget { tax: 1.15, grants: 1.15, swing: 1.2, saved: 0.12, wage: 14.6 },
];
/// Average hourly pay in 2026, in dollars.
const PAY: f64 = 36.9;

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct State {
    /// Savings as a share of yearly spending.
    pub saved: f64,
    /// Spending cut to close gaps, as a share of spending. Below zero they spend more than usual.
    pub cut: f64,
    /// Taxes raised to close gaps, as a share of local GDP.
    pub raised: f64,
    /// Bonds of states and cities, as a share of local GDP.
    pub debt: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct States {
    pub list: [State; NA],
    /// Cut in all state spending, as a share of national GDP.
    pub cut: f64,
    /// Extra taxes of all states, as a share of national GDP.
    pub raised: f64,
    /// What states should have paid into pension funds and did not, as a share of GDP.
    pub pension_gap: f64,
}

impl Default for States {
    fn default() -> Self {
        let mut list = [State::default(); NA];
        for (s, b) in list.iter_mut().zip(&BUDGETS) {
            (s.saved, s.debt) = (b.saved, 0.11);
        }
        Self {
            list,
            cut: 0.0,
            raised: 0.0,
            pension_gap: 0.05,
        }
    }
}

impl States {
    /// Savings of all states as a share of their spending.
    pub fn saved(&self, l: &Local) -> f64 {
        l.mean(|a| self.list[a].saved)
    }

    pub fn debt(&self, l: &Local) -> f64 {
        l.mean(|a| self.list[a].debt)
    }

    /// How much faster people leave a group of states because of its extra taxes, per year.
    pub fn push(&self, a: usize, truce: f64) -> f64 {
        // Stars in science move 1.8% for each percent of tax. Most people move far less.
        -0.10 * (self.list[a].raised - self.raised) * (1.0 - 0.5 * truce)
    }
}

/// State minimum wage as a share of average pay in that group of states.
pub fn wage_floor(a: usize, rich: f64, level: f64) -> f64 {
    let extra = (BUDGETS[a].wage - 7.25) * level + 7.25;
    (extra.max(0.0) / (PAY * rich)).min(0.8)
}

impl Nation {
    pub(crate) fn run_states(&mut self, l: &mut Local, jobless: f64, dt: f64) {
        let grants_now = rule_of(P::StateGrants).map_or(0.0, |r| r.now);
        // Unemployment above its usual level cuts taxes and fills Medicaid.
        let slump = (jobless - self.usual_jobless).clamp(-0.01, 0.12);
        let grants = self.p(P::StateGrants);
        let must = self.p(P::BalancedBudgets);
        let by_tax = self.p(P::GapByTax);
        let goal = self.p(P::RainyFunds);
        let unpaid = 0.004 * (1.0 - self.p(P::StatePensions));
        let mut s = std::mem::take(&mut l.states);
        for (a, (x, b)) in s.list.iter_mut().zip(&BUDGETS).enumerate() {
            let own = OWN * b.tax;
            let given = |g: f64| g * b.grants;
            let spend = own + given(grants_now);
            let lost = own * 1.8 * b.swing * slump.max(-0.01);
            let more = spend * 1.0 * slump.max(0.0);
            // Rich areas lose people and with them part of their tax base.
            let base = own * 0.3 * (l.areas[a].people / l.average_people() - 1.0).clamp(-0.3, 0.3);
            let gap = lost + more - base + given(grants_now) - given(grants) - unpaid;
            // Savings are spent within about two years.
            let used = gap.max(0.0).min(x.saved * spend * 0.7);
            let left = gap - used;
            let close = left.max(0.0) * must;
            let e = ease(2.0, dt);
            // Extra money is saved first, and spent once the fund is as full as it should be.
            let extra = (-gap).max(0.0);
            let full = (x.saved / goal.max(0.01)).min(1.0).powi(4);
            x.cut += ((close * (1.0 - by_tax) - extra * full) / spend - x.cut) * e;
            x.raised += (close * by_tax - x.raised) * e;
            let spare = extra * (1.0 - full) + 0.02 * spend * (goal - x.saved).clamp(-0.5, 0.5);
            x.saved = (x.saved + (spare - used) / spend * dt).clamp(0.0, 0.8);
            x.debt = (x.debt + (left.max(0.0) - close + 0.0033 - 0.03 * x.debt) * dt).max(0.0);
        }
        s.cut = l.mean(|a| {
            let b = &BUDGETS[a];
            s.list[a].cut * (OWN * b.tax + grants_now * b.grants)
        });
        s.raised = l.mean(|a| s.list[a].raised);
        s.pension_gap = (s.pension_gap + unpaid * dt).max(0.0);
        l.push(Ch::Fee, s.raised + self.p(P::StateTax));
        l.states = s;
    }

    /// Change in what states and cities spend on schools, roads and health, as a share of GDP.
    pub fn state_spending(&self) -> f64 {
        self.local
            .as_ref()
            .map_or(0.0, |l| self.p(P::StateTax) - l.states.cut)
    }
}
