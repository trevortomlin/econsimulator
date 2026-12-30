//! Colonies, slavery, rivalry between states, and medicine that travels faster than wealth.
//!
//! All of it plays in invented worlds only. Sizes are judgments, see
//! `docs/research/slumps_empires.md`.

use crate::economy::transport_tech;
use crate::guess::G;
use crate::map::NONE;
use crate::policy::{Gov, P};
use crate::tech::{era_of, has, T};
use crate::types::*;

/// Share of enslaved people who died on the way.
const LOST_AT_SEA: f64 = 0.15;

/// How much medicine a set of technologies gives, in the units of [`Nation::live`].
pub(crate) fn cures(tech: u64) -> f64 {
    0.22 * has(tech, T::Law) as u8 as f64
        + 0.9 * has(tech, T::GermTheory) as u8 as f64
        + 0.9 * has(tech, T::Antibiotics) as u8 as f64
        + 0.4 * has(tech, T::Computers) as u8 as f64
}

impl Nation {
    /// How far law and custom allow slavery when nobody has decided otherwise.
    pub(crate) fn slavery_custom(&self) -> f64 {
        if has(self.tech, T::Electricity) {
            return 0.0;
        }
        let old = match self.gov {
            Gov::Tribe => 0.2,
            Gov::Despotism => 0.6,
            Gov::Feudal | Gov::Authoritarian => 0.3,
            Gov::Monarchy | Gov::Republic => 0.5,
            Gov::Democracy => 0.3,
            Gov::Command => 0.0,
        };
        // Britain ended the trade when its factories were already running.
        if has(self.tech, T::Steam) {
            old * (0.7 - self.gov.voice()).max(0.0)
        } else {
            old
        }
    }

    /// Moves income from enslaved people to their owners, and from colonies to the mother country.
    pub(crate) fn take_tribute(&mut self, regs: &mut [Region]) {
        let tribute = self.guess.of(G::Tribute) * self.p(P::ColonyRule);
        let bondage = self.guess.of(G::Bondage);
        let mut taken = 0.0;
        for r in regs.iter_mut() {
            if r.enslaved > 0.0 {
                let q = &mut r.pop[0];
                let x = (bondage * r.enslaved * q.step_income).clamp(0.0, 0.9 * q.money.max(0.0));
                q.money -= x;
                q.step_income -= x;
                let owner = if r.pop[4].n >= 1.0 { 4 } else { 1 };
                r.pop[owner].money += x;
                r.pop[owner].step_income += x;
            }
            if r.colony {
                for q in &mut r.pop {
                    let x = (tribute * q.step_income).clamp(0.0, 0.9 * q.money.max(0.0));
                    q.money -= x;
                    q.step_income -= x;
                    taken += x;
                }
            }
        }
        if taken > 0.0 {
            self.treasury += 0.5 * taken;
            self.flows.taken += 0.5 * taken;
            self.pay_owners(regs, 0.5 * taken);
        }
    }
}

impl World {
    /// Yearly changes in empires, and in what nations learn from rivals and friends.
    pub(crate) fn empires(&mut self, dt: f64) {
        if !self.new_year(dt) {
            return;
        }
        self.compare_powers();
        self.slave_trade();
        for r in self.regions.iter_mut().filter(|r| r.owner != NONE) {
            let n = &self.nations[r.owner as usize];
            let legal = n.p(P::Slavery);
            // Some are freed or buy themselves free. Where the law ends it, it ends within years.
            r.enslaved *= if legal < 0.05 { 0.6 } else { 0.99 };
            if r.enslaved < 1e-3 {
                r.enslaved = 0.0;
            }
        }
    }

    fn compare_powers(&mut self) {
        let strength: Vec<f64> = self.nations.iter().map(|n| n.strength().max(1.0)).collect();
        let tech: Vec<u64> = self.nations.iter().map(|n| n.tech).collect();
        let alive: Vec<bool> = self.nations.iter().map(|n| n.alive).collect();
        let war = self.chaos.war.min(1.0);
        for i in 0..self.nations.len() {
            if !alive[i] {
                continue;
            }
            let n = &self.nations[i];
            let ways = transport_tech(n.tech);
            let known = n.guess.of(G::Cures) * (0.5 + 0.5 * n.p(P::Openness));
            let (mut rival, mut best) = (0.0f64, 0.0f64);
            for j in (0..tech.len()).filter(|&j| j != i && alive[j] && n.contact[j]) {
                let even = (strength[i] / strength[j]).min(strength[j] / strength[i]);
                let tense = (-n.relations[j]).clamp(0.0, 0.5) * 2.0;
                rival = rival.max(even * tense);
                // Vaccines and clean water come with the ships and wires of either side.
                let reach = ((ways.max(transport_tech(tech[j])) - 0.85) / 1.5).clamp(0.0, 1.0);
                best = best.max(cures(tech[j]) * (known * reach).min(1.0));
            }
            let n = &mut self.nations[i];
            n.spur += (rival * war - n.spur) * 0.1;
            n.cures += (best - n.cures) * 0.04;
        }
    }

    /// Seafaring nations buy people from weaker ones and bring them to their emptiest coast.
    fn slave_trade(&mut self) {
        for i in 0..self.nations.len() {
            let n = &self.nations[i];
            if !n.alive || !has(n.tech, T::Navigation) || n.p(P::Slavery) < 0.15 {
                continue;
            }
            let skill = n.tech.count_ones();
            let room = |r: &Region| r.land / (r.people() + 1.0);
            let to = (self.regions.iter())
                .filter(|r| r.owner as usize == i && r.coastal && r.id != n.capital)
                .max_by(|a, b| room(a).total_cmp(&room(b)))
                .map(|r| r.id as usize);
            let from = (self.regions.iter())
                .filter(|r| {
                    let o = r.owner as usize;
                    r.coastal
                        && o != i
                        && o < self.nations.len()
                        && n.contact[o]
                        && self.nations[o].tech.count_ones() + 5 <= skill
                })
                .max_by(|a, b| a.pop[0].n.total_cmp(&b.pop[0].n))
                .map(|r| r.id as usize);
            let (Some(to), Some(from)) = (to, from) else {
                continue;
            };
            let victims = self.regions[from].owner as usize;
            let sold = (0.01 * n.p(P::Slavery) * self.regions[from].pop[0].n)
                .min(0.03 * self.regions[to].people());
            let r = &mut self.regions[from];
            r.pop[0].n -= sold;
            // Raids for captives ruin trust, roads and schools where they happen.
            r.unrest = (r.unrest + 0.03).min(1.0);
            r.infra *= 0.99;
            r.literacy *= 0.99;
            let r = &mut self.regions[to];
            let came = sold * (1.0 - LOST_AT_SEA);
            let all = r.pop[0].n + came;
            r.enslaved = ((r.enslaved * r.pop[0].n + came) / all.max(1.0)).min(0.9);
            let share = (came / (r.people() + came).max(1.0)) as f32;
            for (k, x) in r.culture.iter_mut().enumerate() {
                *x += ((k == victims) as u8 as f32 - *x) * share;
            }
            r.pop[0].n = all;
            self.turmoil.shipped += sold;
        }
    }

    /// `to` takes up to four overseas regions, one at a time from the weakest nation that has one.
    pub(crate) fn scramble(&mut self, to: usize) {
        let mut won = 0;
        for _ in 0..4 {
            let open = |r: &Region| {
                let o = r.owner as usize;
                o < self.nations.len()
                    && o != to
                    && r.id != self.nations[o].capital
                    && (r.neighbors.iter()).all(|&q| self.regions[q as usize].owner as usize != to)
            };
            let weak = |r: &Region| self.nations[r.owner as usize].strength();
            let pick = (self.regions.iter())
                .filter(|r| open(r))
                .min_by(|a, b| weak(a).total_cmp(&weak(b)))
                .map(|r| r.id as usize);
            let Some(r) = pick else { break };
            let from = self.regions[r].owner as usize;
            self.transfer(r, to);
            self.regions[r].colony = true;
            self.nations[from].relations[to] = -0.5;
            self.nations[to].contact[from] = true;
            self.nations[from].contact[to] = true;
            won += 1;
        }
        if won > 0 {
            let text = format!("took {won} regions overseas as colonies");
            self.nations[to].log.push((EventKind::War, text));
        }
    }

    /// Whether land that `to` takes becomes a colony: ruled from overseas by a more advanced state.
    pub(crate) fn becomes_colony(&self, region: usize, from: usize, to: usize) -> bool {
        let (old, new) = (&self.nations[from], &self.nations[to]);
        let joined = self.regions[region].neighbors.iter().any(|&q| {
            let r = &self.regions[q as usize];
            r.owner as usize == to && !r.colony
        });
        has(new.tech, T::Navigation) && !joined && old.tech.count_ones() < new.tech.count_ones()
    }

    /// Whether `x` sees `y` as easy prey for its empire.
    pub(crate) fn prey(&self, x: usize, y: usize, edge: f64) -> bool {
        let (a, b) = (&self.nations[x], &self.nations[y]);
        // After the world wars taking colonies went out of fashion.
        has(a.tech, T::Navigation)
            && has(a.tech, T::Gunpowder)
            && !has(a.tech, T::Radio)
            && era_of(a.tech) > era_of(b.tech)
            && edge > 2.0
    }
}
