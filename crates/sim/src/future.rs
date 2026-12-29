//! Technology that is only starting now: clean energy, space, brain implants and slower aging.
//!
//! Costs fall with cumulative use, not with the calendar, so a stalled market stays expensive.

use crate::policy::P;
use crate::tech::{has, T};
use crate::types::good::*;
use crate::types::*;
use serde::{Deserialize, Serialize};

/// Assumptions about the future that nobody can know yet.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct FutureParams {
    /// Share of output lost at 1 degree of warming. Losses grow with the square of warming.
    pub damage: f64,
    /// Cost cut of clean energy for each doubling of all that was ever built.
    pub clean_learning: f64,
    /// Cost cut of launches for each doubling of all mass ever launched.
    pub launch_learning: f64,
    /// Extra output of a healthy person with a brain implant. No evidence supports more than 0 yet.
    pub implant_gain: f64,
    /// Largest share of people who would ever take an implant for work.
    pub implant_ceiling: f64,
    /// Share by which longevity medicine can cut death rates.
    pub longevity: f64,
    /// Yearly odds of recessions, crises and disasters next to the record. Only for America today.
    pub risk: f64,
    /// Yearly chance of a war over Taiwan. Nobody publishes a sound number.
    pub taiwan: f64,
    /// Yearly growth of productivity without AI. Only for America today.
    pub progress: f64,
    /// Dollars per kilowatt to build a reactor under the rules of 2025. Only for America today.
    pub reactor: f64,
}

impl Default for FutureParams {
    fn default() -> Self {
        Self {
            damage: 0.0035,
            clean_learning: 0.20,
            launch_learning: 0.21,
            implant_gain: 0.0,
            implant_ceiling: 0.4,
            longevity: 0.25,
            risk: 1.0,
            taiwan: 0.0,
            progress: 0.013,
            reactor: 10_000.0,
        }
    }
}

impl FutureParams {
    pub const FIELDS: [(&'static str, f64, f64, &'static str); 10] = [
        ("Climate damage", 0.0, 0.03, "Share of output lost at 1 C, growing with the square. 0.0035 is DICE 2023. Newer studies go several times higher."),
        ("Clean energy learning", 0.0, 0.4, "Cost cut per doubling. Solar and batteries ran at about 0.20."),
        ("Launch learning", 0.0, 0.5, "Cost cut per doubling of mass launched. 0.21 over all history, more since 1989."),
        ("Implant productivity", 0.0, 0.5, "Extra output of a healthy person with an implant. No study shows a gain yet, so 0 is the default."),
        ("Implant ceiling", 0.0, 1.0, "Largest share who would take an implant for work."),
        ("Longevity effect", 0.0, 0.8, "Largest cut in death rates from slowing aging. A guess."),
        ("Risk", 0.0, 3.0, "Odds of recessions, crises and disasters next to the record. America today only."),
        ("Taiwan war odds", 0.0, 0.1, "Yearly chance. Nobody publishes a sound number, so 0 is the default. America today only."),
        ("Productivity trend", 0.0, 0.03, "Yearly growth without AI. 0.013 matches 2000 to 2024. America today only."),
        ("Reactor cost", 2000.0, 15000.0, "Dollars per kilowatt. 10000 is a guess for the next US plants. Korea builds near 2500, the last US ones cost far more. America today only."),
    ];

    pub fn get(&self, i: usize) -> f64 {
        [
            self.damage,
            self.clean_learning,
            self.launch_learning,
            self.implant_gain,
            self.implant_ceiling,
            self.longevity,
            self.risk,
            self.taiwan,
            self.progress,
            self.reactor,
        ][i]
    }

    pub fn set(&mut self, i: usize, v: f64) {
        *[
            &mut self.damage,
            &mut self.clean_learning,
            &mut self.launch_learning,
            &mut self.implant_gain,
            &mut self.implant_ceiling,
            &mut self.longevity,
            &mut self.risk,
            &mut self.taiwan,
            &mut self.progress,
            &mut self.reactor,
        ][i] = v;
    }
}

/// World totals that drive learning.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Frontier {
    /// Clean energy ever made, in years of world energy use.
    pub clean_made: f64,
    /// Cost of clean energy next to fossil energy without taxes.
    pub clean_cost: f64,
    /// Tonnes ever sent to orbit.
    pub launched: f64,
    /// Tonnes sent per year.
    pub launches: f64,
    /// Growth in things worth doing in orbit since rockets became reusable.
    pub uses: f64,
    /// Share of the saving from reuse that has reached the market.
    pub reuse: f64,
    /// Dollars per kilogram to low orbit.
    pub launch_cost: f64,
}

/// Clean energy ever made when it first competes, and its cost then.
const CLEAN_FIRST: (f64, f64) = (0.02, 2.5);
/// Tonnes launched up to 2025, the yearly rate and the average cost per kilogram.
const LAUNCH_NOW: (f64, f64, f64) = (32_000.0, 3_300.0, 3_868.0);

impl Default for Frontier {
    fn default() -> Self {
        Self {
            clean_made: CLEAN_FIRST.0,
            clean_cost: CLEAN_FIRST.1,
            launched: LAUNCH_NOW.0,
            launches: 0.0,
            uses: 1.0,
            reuse: 0.0,
            launch_cost: LAUNCH_NOW.2,
        }
    }
}

fn learned(first: f64, now: f64, rate: f64) -> f64 {
    (now / first).max(1.0).powf((1.0 - rate).log2())
}

impl World {
    pub fn advance_future(&mut self, dt: f64) {
        let p = self.future;
        let total: f64 = self
            .nations
            .iter()
            .filter(|n| n.alive)
            .map(|n| n.flows.sector[ENERGY])
            .sum::<f64>()
            .max(1e-9);
        let clean: f64 = self
            .nations
            .iter()
            .filter(|n| n.alive)
            .map(|n| n.clean * n.flows.sector[ENERGY] / total)
            .sum();
        let f = &mut self.frontier;
        f.clean_made += clean * dt;
        f.clean_cost =
            (CLEAN_FIRST.1 * learned(CLEAN_FIRST.0, f.clean_made, p.clean_learning)).max(0.15);

        let gdp: f64 = self
            .nations
            .iter()
            .filter(|n| n.alive && has(n.tech, T::ReusableRockets))
            .map(|n| n.flows.real_gdp)
            .sum();
        if gdp > 0.0 {
            let all: f64 = self.nations.iter().map(|n| n.flows.real_gdp).sum::<f64>();
            let paid: f64 = self
                .nations
                .iter()
                .map(|n| n.p(P::SpaceProgram) * n.flows.real_gdp)
                .sum::<f64>()
                / all.max(1e-9);
            // Cheaper launches find new uses, but not without limit.
            let demand = LAUNCH_NOW.1
                * (gdp / all.max(1e-9))
                * f.uses
                * (f.launch_cost / LAUNCH_NOW.2).powf(-0.8)
                * (0.7 + 100.0 * paid);
            f.launches += (demand - f.launches) * ease(0.15, dt);
            f.launched += f.launches * dt;
            f.uses *= (0.08 * (1.0 - f.uses / 60.0) * dt).exp();
            f.reuse += (1.0 - f.reuse) * ease(0.10, dt);
            f.launch_cost = (LAUNCH_NOW.2
                * (1.0 - 0.6 * f.reuse)
                * learned(LAUNCH_NOW.0, f.launched, p.launch_learning))
            .max(15.0);
        }
        let f = self.frontier;
        for n in self.nations.iter_mut().filter(|n| n.alive) {
            n.spread_future(&p, &f, dt);
        }
    }
}

impl Nation {
    fn spread_future(&mut self, p: &FutureParams, f: &Frontier, dt: f64) {
        if has(self.tech, T::Renewables) && self.local.is_none() {
            // Sun and wind fill about a third of the grid before storage is needed.
            let top = if has(self.tech, T::Storage) {
                0.85
            } else {
                0.38
            };
            let push = 1.0 + 1.5 * self.p(P::CarbonTax) + 40.0 * self.p(P::GreenSubsidy);
            let edge = (push / f.clean_cost).ln();
            let pace = 0.12 / (1.0 + (-1.6 * edge).exp());
            let x = self.clean.max(0.01);
            self.clean = (x + pace * x * (1.0 - x / top) * dt).clamp(0.0, 0.92);
        }
        if has(self.tech, T::NeuralInterface) {
            let help = self.p(P::NeuralAccess);
            // Medical use is small. Work use only spreads if implants really help.
            let wanted = if p.implant_gain > 0.0 {
                p.implant_ceiling
            } else {
                0.0
            };
            let reach: [f64; NC] = [0.15, 0.3, 0.45, 0.9, 1.0];
            for c in 0..NC {
                let top = 0.002 + wanted * (reach[c] + (1.0 - reach[c]) * help);
                let x = self.implants[c].max(0.0002);
                self.implants[c] = x + 0.35 * x * (1.0 - x / top) * dt;
            }
        }
        if has(self.tech, T::Longevity) {
            self.long_life += (p.longevity - self.long_life) * ease(0.06, dt);
        }
        if has(self.tech, T::AsteroidMining) {
            // Ore from space only matters once lifting the machines is cheap.
            let cheap = (200.0 / f.launch_cost).min(3.0);
            self.space_ore += (cheap - self.space_ore) * ease(0.08, dt);
        }
    }

    /// Productivity gain from cheap access to orbit.
    pub fn space_gain(&self, f: &Frontier) -> f64 {
        if !has(self.tech, T::ReusableRockets) {
            return 0.0;
        }
        let more = (f.launches / LAUNCH_NOW.1).max(0.1).ln().max(0.0);
        more * if has(self.tech, T::OrbitalIndustry) {
            0.012
        } else {
            0.004
        }
    }
}
