//! Foreign trade of the United States by partner: tariffs, detours and retaliation.
//!
//! The nations on the map are invented. This ledger splits American trade over the real partners
//! and passes the total effect of tariffs on to the map.

use crate::local::Local;
use crate::policy::P;
use crate::rules::Ch;
use crate::types::*;
use serde::{Deserialize, Serialize};

pub const NQ: usize = 6;

pub struct Partner {
    pub name: &'static str,
    /// Share of American goods imports and exports, about 2025.
    imports: f64,
    exports: f64,
    /// Tariff collected in 2026.
    now: f64,
    /// How fully the partner answers a tariff with one of its own.
    answers: f64,
    extra: P,
}

/// Shares are from Census trade figures, tariffs from the Bloomberg tracker. How partners answer is
/// judged from 2018 and 2025: China matched tariffs, Canada partly, the others hardly.
#[rustfmt::skip]
pub const PARTNERS: [Partner; NQ] = [
    Partner { name: "China", imports: 0.09, exports: 0.05, now: 0.222, answers: 0.9, extra: P::TariffChina },
    Partner { name: "European Union", imports: 0.185, exports: 0.18, now: 0.098, answers: 0.4, extra: P::TariffEu },
    Partner { name: "Mexico", imports: 0.155, exports: 0.16, now: 0.086, answers: 0.3, extra: P::TariffMexico },
    Partner { name: "Canada", imports: 0.115, exports: 0.16, now: 0.085, answers: 0.6, extra: P::TariffCanada },
    Partner { name: "Japan", imports: 0.043, exports: 0.04, now: 0.135, answers: 0.1, extra: P::TariffJapan },
    Partner { name: "Other countries", imports: 0.412, exports: 0.41, now: 0.105, answers: 0.25, extra: P::TariffRest },
];

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Partners {
    /// Share of imports by partner.
    pub imports: [f64; NQ],
    /// Exports to each partner next to a world without new tariffs.
    pub exports: [f64; NQ],
    /// American tariff on each partner.
    pub tariff: [f64; NQ],
    /// New tariffs of the partners on American goods.
    pub answer: [f64; NQ],
    /// Change in the average tariff, weighted by what is still bought.
    pub extra: f64,
}

impl Default for Partners {
    fn default() -> Self {
        Self {
            imports: PARTNERS.each_ref().map(|p| p.imports),
            exports: [1.0; NQ],
            tariff: PARTNERS.each_ref().map(|p| p.now),
            answer: [0.0; NQ],
            extra: 0.0,
        }
    }
}

impl Partners {
    /// Share of all exports lost to retaliation.
    pub fn lost(&self) -> f64 {
        (0..NQ)
            .map(|i| PARTNERS[i].exports * (1.0 - self.exports[i]))
            .sum()
    }
}

impl Nation {
    pub(crate) fn run_partners(&mut self, l: &mut Local, dt: f64) {
        let q = &mut l.partners;
        let broken = 0.12 * -self.rules.felt(P::NorthTrade);
        let mut weight = [0.0; NQ];
        let mut waste = 0.0;
        for (i, p) in PARTNERS.iter().enumerate() {
            let near = matches!(p.extra, P::TariffMexico | P::TariffCanada);
            let new = self.p(p.extra) + if near { broken } else { 0.0 };
            q.tariff[i] = (p.now + new).max(0.0);
            // Buyers switch to other sellers, with an elasticity of about 3 over a few years.
            let dear = ((1.0 + q.tariff[i]) / (1.0 + p.now)).ln();
            weight[i] = p.imports * (-3.0 * dear).exp();
            // Loss from buying at the wrong place grows with the square of the tariff.
            waste += p.imports * 0.5 * 3.0 * dear * dear;
            let answer = (p.answers * new).max(0.0);
            q.answer[i] += (answer - q.answer[i]) * ease(1.5, dt);
            let want = (-2.0 * (1.0 + q.answer[i]).ln()).exp();
            q.exports[i] += (want - q.exports[i]) * ease(0.8, dt);
        }
        let all: f64 = weight.iter().sum::<f64>().max(1e-9);
        for (share, w) in q.imports.iter_mut().zip(weight) {
            *share += (w / all - *share) * ease(0.6, dt);
        }
        q.extra = (0..NQ)
            .map(|i| q.imports[i] * (q.tariff[i] - PARTNERS[i].now))
            .sum();
        let lost = q.lost();
        // China sells nine tenths of refined rare earths and stops when a fight gets serious.
        let fight = (q.tariff[0] - PARTNERS[0].now - 0.2).clamp(0.0, 0.6)
            + 0.3 * self.rules.felt(P::ChipControls).max(0.0);
        let stock = (self.rules.felt(P::MineralStock) / 0.001).clamp(0.0, 1.0);
        let short = fight * (1.0 - stock);
        // Goods imports are about 11% of GDP. Farms sell a fifth of what they grow abroad.
        l.push(Ch::Output, -0.11 * waste);
        l.push(Ch::Food, -0.15 * lost);
        l.push(Ch::Machines, -0.08 * lost - 0.04 * short);
        l.push(Ch::Goods, -0.03 * lost);
        l.push(Ch::Compute, -0.02 * short);
    }

    /// Import tariff in force, with the extra tariffs on single partners.
    pub fn tariff(&self) -> f64 {
        let extra = self.local.as_ref().map_or(0.0, |l| l.partners.extra);
        (self.p(P::Tariff) + extra).max(0.0)
    }
}
