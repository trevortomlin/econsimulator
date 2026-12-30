//! Everything that happens between nations or to the land: exploration, settlement, trade, war,
//! secession, disease and disasters.

use crate::economy::{modernity, transport_tech, Work};
use crate::guess::G;
use crate::map::{distance, neighbors, Terrain, NONE};
use crate::policy::{Gov, P};
use crate::tech::{era_of, has, T};
use crate::turmoil::UNBELIEF;
use crate::types::good::*;
use crate::types::*;

/// Relative difficulty of shipping each good. Zero means it is not traded.
const FREIGHT: [f64; NG] = [1.2, 1.6, 0.9, 1.1, 0.6, 0.7, 0.0, 0.3, 0.2];

/// How much buyers care for foreign makes of a good that is also made at home. Cars and clothes
/// differ by maker, grain and coal hardly do.
const VARIETY: [f64; NG] = [0.3, 0.1, 0.4, 0.5, 1.0, 1.0, 0.0, 0.3, 0.3];

fn war_tech(tech: u64) -> f64 {
    [
        (T::Bronze, 1.2),
        (T::Iron, 1.3),
        (T::Engineering, 1.1),
        (T::Gunpowder, 1.7),
        (T::Railways, 1.2),
        (T::Steel, 1.5),
        (T::Combustion, 1.9),
        (T::Radio, 1.2),
        (T::Computers, 1.5),
        (T::MachineLearning, 1.3),
        (T::Robotics, 1.3),
    ]
    .iter()
    .filter(|(t, _)| has(tech, *t))
    .map(|(_, x)| x)
    .product()
}

impl Nation {
    pub fn strength(&self) -> f64 {
        let kit = (self.equipment / self.soldiers.max(1.0)).min(40.0);
        self.soldiers
            * (0.5 + kit.sqrt())
            * war_tech(self.tech)
            * (1.0 - 0.4 * self.exhaustion)
            * (0.85 + 0.3 * self.leader.skill)
    }
}

impl World {
    pub(crate) fn new_year(&self, dt: f64) -> bool {
        dt >= 1.0 || (self.year + dt + 1e-9).floor() > (self.year + 1e-9).floor()
    }

    pub fn at_war(&self, a: u8, b: u8) -> bool {
        self.wars
            .iter()
            .any(|w| (w.attacker == a && w.defender == b) || (w.attacker == b && w.defender == a))
    }

    pub fn explore(&mut self, dt: f64) {
        if !self.new_year(dt) {
            return;
        }
        let (w, h) = (self.width, self.height);
        for i in 0..self.nations.len() {
            let n = &self.nations[i];
            if !n.alive || n.edge.is_empty() {
                continue;
            }
            let late = era_of(n.tech) >= 4;
            let land = if late { 0.5 } else { 0.03 };
            let coast = if has(n.tech, T::Sailing) { 0.12 } else { 0.0 };
            let ocean = if has(n.tech, T::Navigation) {
                0.4
            } else if has(n.tech, T::Compass) {
                0.12
            } else {
                0.0
            };
            let mut found = Vec::new();
            let mut edge = std::mem::take(&mut self.nations[i].edge);
            edge.retain(|&x| {
                let x = x as usize;
                if self.nations[i].knows_hex(x) {
                    return false;
                }
                let rate = match self.hexes[x].terrain {
                    Terrain::Ocean => ocean,
                    Terrain::Coast => coast + land * 0.7,
                    Terrain::Mountain | Terrain::Desert => land * 0.4,
                    _ => land,
                };
                let seen = rate > 0.0 && self.rng.f() < rate;
                if seen {
                    found.push(x);
                }
                !seen
            });
            self.nations[i].edge = edge;
            for x in found {
                self.nations[i].reveal(x, w, h);
                let o = self.hexes[x].owner;
                if o != NONE && o as usize != i && !self.nations[i].contact[o as usize] {
                    self.meet(i, o as usize);
                }
            }
        }
        // Expansion can also bring borders into view.
        for r in 0..self.regions.len() {
            let a = self.regions[r].owner;
            if a == NONE {
                continue;
            }
            for k in 0..self.regions[r].neighbors.len() {
                let b = self.regions[self.regions[r].neighbors[k] as usize].owner;
                if b != NONE && b != a && !self.nations[a as usize].contact[b as usize] {
                    self.meet(a as usize, b as usize);
                }
            }
        }
        for i in 0..self.nations.len() {
            if self.nations[i].alive {
                self.settle(i as u8);
            }
        }
    }

    fn meet(&mut self, a: usize, b: usize) {
        self.nations[a].contact[b] = true;
        self.nations[b].contact[a] = true;
        let mood = self.rng.range(-0.25, 0.35);
        self.nations[a].relations[b] = mood;
        self.nations[b].relations[a] = mood;
        let text = format!("made contact with {}", self.nations[b].name);
        self.log(a as u8, EventKind::Explore, text);
        // Peoples that grew up apart have not met each other's diseases.
        let mean = |w: &World, n: usize| {
            let (mut s, mut p) = (0.0, 1e-9);
            for r in w.regions.iter().filter(|r| r.owner == n as u8) {
                s += r.immunity * r.people();
                p += r.people();
            }
            s / p
        };
        let (x, y) = (mean(self, a), mean(self, b));
        if (x - y).abs() > 0.2 {
            let weak = if x < y { a } else { b };
            for r in self.regions.iter_mut().filter(|r| r.owner == weak as u8) {
                r.plague = r.plague.max(1.2 * (x - y).abs());
            }
            let text = "was struck by diseases brought by strangers".to_string();
            self.log(weak as u8, EventKind::Disaster, text);
        }
    }

    /// Sends settlers to the best open region in reach.
    fn settle(&mut self, id: u8) {
        let n = &self.nations[id as usize];
        let (sail, ocean) = (has(n.tech, T::Sailing), has(n.tech, T::Navigation));
        let home = self.regions[n.capital as usize].city as usize;
        let tools = n.productivity()[FOOD] / 2.7;
        let mut best: Option<(f64, usize, usize)> = None;
        for r in &self.regions {
            if r.owner != NONE {
                continue;
            }
            let seen = r.hexes.iter().filter(|&&h| n.knows_hex(h as usize)).count();
            if seen * 2 < r.hexes.len() {
                continue;
            }
            let near = r
                .neighbors
                .iter()
                .map(|&j| &self.regions[j as usize])
                .filter(|s| s.owner == id)
                .max_by(|a, b| a.people().total_cmp(&b.people()));
            let by_sea = || {
                if !sail || !r.coastal {
                    return None;
                }
                self.regions
                    .iter()
                    .filter(|s| s.owner == id && s.coastal)
                    .filter(|s| {
                        ocean || distance(s.city as usize, r.city as usize, self.width) < 14.0
                    })
                    .max_by(|a, b| a.people().total_cmp(&b.people()))
            };
            let Some(from) = near.or_else(by_sea) else {
                continue;
            };
            let far = distance(home, r.city as usize, self.width);
            let value = (r.land + 4000.0 * (r.ore + r.coal * 0.3 + r.precious)) / (6.0 + far);
            if best.is_none_or(|b| value > b.0) {
                best = Some((value, r.id as usize, from.id as usize));
            }
        }
        let Some((_, to, from)) = best else { return };
        let crowd = self.regions[from].people() / (self.regions[from].land * tools.powf(1.8));
        let rate = 0.012 + 0.05 * (crowd - 0.4).clamp(0.0, 1.5);
        if self.regions[from].people() < 4000.0 || self.rng.f() > rate {
            return;
        }
        let overseas = !self.regions[to]
            .neighbors
            .iter()
            .any(|&q| self.regions[q as usize].owner == id);
        let natives = std::mem::take(&mut self.regions[to].natives);
        let mut movers = [Pop::default(); NC];
        for c in 0..NC {
            let q = &mut self.regions[from].pop[c];
            let share = 0.08;
            movers[c] = Pop {
                n: q.n * share,
                money: q.money.max(0.0) * share,
                equity: q.equity * share,
                income: q.income * share,
                ..*q
            };
            q.n -= movers[c].n;
            q.money -= movers[c].money;
            q.equity -= movers[c].equity;
            q.income -= movers[c].income;
        }
        let settlers: f64 = movers.iter().map(|q| q.n).sum();
        movers[0].n += natives;
        let src = &self.regions[from];
        let (culture, religion, literacy) = (src.culture, src.religion, src.literacy);
        let (wage, immunity) = (src.wage, src.immunity);
        let r = &mut self.regions[to];
        r.pop = movers;
        r.wage = wage;
        r.literacy = literacy * 0.7;
        r.immunity = immunity;
        r.enslaved = 0.0;
        r.colony = overseas && natives > settlers;
        r.religion = religion;
        let k = (settlers / (settlers + natives).max(1.0)) as f32;
        for (x, y) in r.culture.iter_mut().zip(culture) {
            *x = y * k;
        }
        r.culture[id as usize] += 1.0 - k;
        let name = r.name.clone();
        self.claim(to, id);
        for h in self.regions[to].hexes.clone() {
            self.nations[id as usize].reveal(h as usize, self.width, self.height);
        }
        self.log(id, EventKind::Explore, format!("settled {name}"));
    }

    /// Ships goods from cheap to expensive markets. Payment moves base money between nations.
    pub fn trade_goods(&mut self, groups: &[Vec<Region>], works: &mut [Work], dt: f64) {
        let k = self.nations.len();
        for n in &mut self.nations {
            let e = ease(1.5, dt);
            n.flows.exports *= 1.0 - e;
            n.flows.imports *= 1.0 - e;
        }
        let stock: Vec<[f64; NG]> = works.iter().map(|w| w.firms.stock).collect();
        let output: Vec<[f64; NG]> = works.iter().map(|w| w.firms.output).collect();
        let mut touching = [[false; MAXN]; MAXN];
        let mut coast = [false; MAXN];
        let mut owner = vec![
            NONE;
            self.regions
                .len()
                .max(groups.iter().map(Vec::len).sum::<usize>())
        ];
        for r in groups.iter().flatten() {
            if r.id as usize >= owner.len() {
                owner.resize(r.id as usize + 1, NONE);
            }
            owner[r.id as usize] = r.owner;
        }
        let mut center = [0usize; MAXN];
        for r in groups.iter().flatten() {
            let a = r.owner as usize;
            coast[a] |= r.coastal;
            if self.nations[a].capital == r.id {
                center[a] = r.city as usize;
            }
            for &q in &r.neighbors {
                let b = owner.get(q as usize).copied().unwrap_or(NONE);
                if b != NONE {
                    touching[a][b as usize] = true;
                }
            }
        }
        let mut left = [[0.0f64; NG]; MAXN];
        for i in 0..k {
            for g in 0..NG {
                left[i][g] = stock[i][g] * 0.6;
            }
        }
        let mut budget: Vec<f64> = self
            .nations
            .iter()
            .enumerate()
            .map(|(i, n)| {
                let owed = (-n.importer_cash / (0.05 * n.flows.gdp + 1e-9)).clamp(0.0, 1.0);
                // Imports drain money from the country, so they stop when it runs short.
                // Beyond what exports earn, foreigners give only limited credit.
                let cash = n.money_with(&groups[i], works[i].firms.cash).max(0.0);
                // Under metal money a trade gap is paid in coin, so it ends when the coin runs out.
                let reserves = if n.fiat() {
                    cash
                } else {
                    cash.min(4.0 * n.base_money.max(0.0))
                };
                let means = (0.3 * cash).min((n.flows.exports + 0.038 * reserves) * dt);
                (0.6 * n.flows.gdp * dt * (1.0 - owed)).min(means)
            })
            .collect();
        let mut sold = [[0.0f64; NG]; MAXN];
        // Sizes in one currency, for how many makes each nation has to offer.
        let size: Vec<f64> = self
            .nations
            .iter()
            .map(|n| {
                if n.alive {
                    n.flows.gdp * n.exchange
                } else {
                    0.0
                }
            })
            .collect();
        let whole: f64 = size.iter().sum::<f64>().max(1e-9);
        for i in 0..k {
            for j in 0..k {
                if i == j {
                    continue;
                }
                let (a, b) = (&self.nations[i], &self.nations[j]);
                let sea = coast[i] && coast[j] && has(a.tech, T::Sailing) | has(b.tech, T::Sailing);
                let open = a.alive
                    && b.alive
                    && a.contact[j]
                    && (touching[i][j] || sea)
                    && !groups[i].is_empty()
                    && !groups[j].is_empty()
                    && !self.wars.iter().any(|w| {
                        (w.attacker as usize == i && w.defender as usize == j)
                            || (w.attacker as usize == j && w.defender as usize == i)
                    });
                if !open {
                    for g in 0..NG {
                        self.trade[trade_ix(i, j, g)] = 0.0;
                    }
                    continue;
                }
                let tech = 0.5 * (transport_tech(a.tech) + transport_tech(b.tech));
                let far = distance(center[i], center[j], self.width) / self.width as f64;
                let trust = 0.5 + 0.5 * a.relations[j].clamp(-1.0, 1.0);
                let policy = a.p(P::Openness).min(b.p(P::Openness));
                // War elsewhere raises risk and insurance costs for shipping.
                let risk = 1.0 + 0.3 * (a.exhaustion + b.exhaustion);
                let road = (0.25 + 2.2 * far) / (1.0 + 0.8 * tech) * risk
                    + 0.15 * (1.0 - trust)
                    + 0.8 * (1.0 - policy).powi(2);
                let tariff = b.tariff();
                let fx = a.exchange / b.exchange;
                let taste = 1.5 * modernity(a.tech).min(modernity(b.tech)) * size[i]
                    / (whole - size[j]).max(1e-9);
                let radio = has(a.tech, T::Radio) && has(b.tech, T::Radio);
                for g in 0..NG {
                    let at = trade_ix(i, j, g);
                    let live = FREIGHT[g] > 0.0
                        && (g != KNOW || radio)
                        && crate::economy::unlocked(a.tech, g)
                        && crate::economy::unlocked(b.tech, g)
                        && policy > 0.02;
                    if !live {
                        self.trade[at] = 0.0;
                        continue;
                    }
                    let land_cost = a.price[g] * fx * (1.0 + road * FREIGHT[g]) * (1.0 + tariff);
                    let gain = (b.price[g] / land_cost).ln().clamp(-1.5, 1.5);
                    let mut q = self.trade[at];
                    if gain > 0.03 {
                        q = q.max(0.003 * output[i][g]);
                    }
                    q *= (1.4 * gain * dt).exp();
                    // Buyers want some of each make, less of it the more it costs to bring in.
                    let dear = (land_cost / b.price[g].max(1e-12)).clamp(0.5, 20.0);
                    let wanted = taste * VARIETY[g] * output[j][g] * dear.powi(-3);
                    q = q.max(wanted);
                    let most = (0.30 * output[i][g]).min(0.12 * b.flows.gdp / b.price[g].max(1e-9));
                    q = q.min(most * policy.max(0.05));
                    if q < 1e-6 * output[i][g] {
                        q = 0.0;
                    }
                    self.trade[at] = q;
                    let price = a.price[g] * fx;
                    let x = (q * dt).min(left[i][g]).min(budget[j] / price.max(1e-12));
                    if x > 0.0 {
                        left[i][g] -= x;
                        budget[j] -= x * price;
                        sold[i][g] += x;
                    }
                    self.scratch.push((i as u8, j as u8, g as u8, x));
                }
            }
        }
        for (i, j, g, x) in std::mem::take(&mut self.scratch) {
            let (i, j, g) = (i as usize, j as usize, g as usize);
            if x <= 0.0 {
                continue;
            }
            let pay = x * self.nations[i].price[g];
            let cost = pay * self.nations[i].exchange / self.nations[j].exchange;
            let e = ease(1.5, dt) / dt;
            self.nations[i].base_money += pay;
            self.nations[i].flows.exports += pay * e;
            let b = &mut self.nations[j];
            let duty = cost * b.tariff();
            b.base_money -= cost;
            b.importer_cash -= cost + duty;
            b.treasury += duty;
            b.flows.taken += duty;
            b.flows.imports += cost * e;
            b.import_stock[g] += x * 0.97;
        }
        // Firms hand the goods over when the market opens.
        for (i, w) in works.iter_mut().enumerate() {
            for g in 0..NG {
                if stock[i][g] > 0.0 {
                    w.shipped[g] = sold[i][g] / stock[i][g];
                    w.firms.stock[g] -= sold[i][g];
                }
            }
        }
        if self.history.is_none() {
            for n in &mut self.nations {
                let abroad = n.flows.imports.min(n.flows.exports) / n.flows.gdp.max(1e-9);
                // Rulers whom nobody can vote out protect their friends from rivals.
                let closed = (n.gov == Gov::Authoritarian) as u8 as f64;
                let years = 1.0 - (-n.gov_age / 20.0).exp();
                let goal = (1.0 - abroad.clamp(0.0, 0.5)).powf(-n.guess.of(G::TradeGain))
                    * (1.0 - n.guess.of(G::Autocrat) * closed * years);
                n.variety += (goal - n.variety) * ease(0.3, dt);
            }
        }
        for n in &mut self.nations {
            if n.alive && has(n.tech, T::Fiat) {
                let balance = (n.flows.exports - n.flows.imports) / n.flows.gdp.max(1e-9);
                n.exchange *= ((0.8 * balance.clamp(-0.5, 0.5) - n.inflation) * dt).exp();
                n.exchange = n.exchange.clamp(1e-9, 1e9);
            }
        }
    }

    pub fn diplomacy(&mut self, dt: f64) {
        self.drop_dead();
        if !self.new_year(dt) {
            return;
        }
        let k = self.nations.len();
        let mut border = [[false; MAXN]; MAXN];
        for r in self.regions.iter().filter(|r| r.owner != NONE) {
            for &q in &r.neighbors {
                let o = self.regions[q as usize].owner;
                if o != NONE && o != r.owner {
                    border[r.owner as usize][o as usize] = true;
                }
            }
        }
        for i in 0..k {
            for j in 0..i {
                if !self.nations[i].alive || !self.nations[j].alive || !self.nations[i].contact[j] {
                    continue;
                }
                let (a, b) = (&self.nations[i], &self.nations[j]);
                let free = a.gov == Gov::Democracy && b.gov == Gov::Democracy;
                let flow: f64 = (0..NG)
                    .map(|g| {
                        self.trade[trade_ix(i, j, g)] * a.price[g]
                            + self.trade[trade_ix(j, i, g)] * b.price[g]
                    })
                    .sum();
                let bond = (flow / (a.flows.gdp.min(b.flows.gdp) + 1e-9)).min(0.3);
                let goal = 0.05 + 1.2 * bond + if free { 0.45 } else { 0.0 }
                    - if border[i][j] { 0.35 } else { 0.0 }
                    - if a.gov != b.gov && era_of(a.tech) >= 4 {
                        0.12
                    } else {
                        0.0
                    }
                    + self.affinity(i, j);
                let noise = 0.09 * self.rng.normal();
                let old = self.nations[i].relations[j];
                let new = (old + (goal - old) * 0.06 + noise).clamp(-1.0, 1.0);
                self.nations[i].relations[j] = new;
                self.nations[j].relations[i] = new;
                self.incident(i, j);
                let new = self.nations[i].relations[j];

                let reach = border[i][j]
                    || (has(self.nations[i].tech, T::Navigation)
                        && has(self.nations[j].tech, T::Navigation));
                if !reach || self.at_war(i as u8, j as u8) {
                    continue;
                }
                if self.allied(i, j) {
                    continue;
                }
                // Each side guesses the odds, and allies of the other side count.
                let fog = 0.45 * self.chaos.irrational;
                let mut odds = |x: usize, y: usize| {
                    let guess =
                        (fog * (1.5 - self.nations[x].leader.calm) * self.rng.normal()).exp();
                    let foe = self.backed_strength(y).max(1.0);
                    self.nations[x].strength() * guess / foe
                };
                let (oi, oj) = (odds(i, j), odds(j, i));
                let (x, y, edge) = if oi > oj { (i, j, oi) } else { (j, i, oj) };
                let empire = !border[i][j] && self.prey(x, y, edge);
                if new > -0.3 && !empire {
                    continue;
                }
                let new = if empire { new.min(-0.4) } else { new };
                let edge = edge.min(4.0);
                let atom =
                    has(self.nations[i].tech, T::Nuclear) && has(self.nations[j].tech, T::Nuclear);
                let mood = 0.5 + self.cultures[x].militarism;
                // Before states and guns, few quarrels end in conquest.
                let old = era_of(self.nations[x].tech) < 3;
                let rate = if old { 0.022 } else { 0.05 }
                    * (-new - 0.25)
                    * edge
                    * mood
                    * (1.0 - 0.6 * self.nations[x].gov.voice())
                    * if atom { 0.08 } else { 1.0 }
                    * (1.0 - self.nations[x].exhaustion).max(0.0).powi(2)
                    * self.chaos.war
                    * (0.5 + self.nations[x].leader.hawk)
                    * (2.0 * self.nations[x].p(P::Aggression))
                    * (1.0 - 0.6 * self.turmoil.league);
                if self.rng.f() < rate {
                    if empire {
                        self.go_to_war(x, y, WarCause::Empire);
                    } else {
                        self.declare(x, y);
                    }
                }
            }
        }
    }

    fn declare(&mut self, a: usize, b: usize) {
        let ore = |id: usize| {
            self.regions
                .iter()
                .filter(|r| r.owner == id as u8)
                .map(|r| r.ore + r.coal + r.oil)
                .sum::<f64>()
        };
        let holy = 0.6 * self.heresy(a, b);
        let cause = if self.rng.f() < holy {
            WarCause::Faith
        } else if ore(a) < ore(b) * 0.7 {
            WarCause::Resources
        } else if self.nations[a].relations[b] < -0.7 {
            WarCause::Rivalry
        } else {
            WarCause::Territory
        };
        self.go_to_war(a, b, cause);
    }

    /// Moves fronts hex by hex and applies the costs of war.
    pub fn fight(&mut self, dt: f64) {
        if self.wars.is_empty() {
            return;
        }
        let (w, h) = (self.width, self.height);
        let mut hit = vec![0u32; self.regions.len()];
        let mut fronts = [0.0f64; MAXN];
        for w in &self.wars {
            fronts[w.attacker as usize] += 1.0;
            fronts[w.defender as usize] += 1.0;
        }
        for k in 0..self.wars.len() {
            let (a, b) = (
                self.wars[k].attacker as usize,
                self.wars[k].defender as usize,
            );
            let (sa, sb) = (
                self.nations[a].strength() / fronts[a],
                self.nations[b].strength() / fronts[b],
            );
            let ratio = (sa + 1.0) / (sb + 1.0);
            let naval = has(self.nations[a].tech, T::Navigation);
            let mut flips = Vec::new();
            for x in 0..w * h {
                let hx = &self.hexes[x];
                let o = hx.owner as usize;
                if o != a && o != b || hx.region as usize >= self.regions.len() {
                    continue;
                }
                let foe = if o == a { b } else { a };
                let mut touch = 0;
                let mut shore = false;
                for j in neighbors(x, w, h) {
                    touch += (self.hexes[j].owner as usize == foe) as i32;
                    shore |= !self.hexes[j].terrain.is_land();
                }
                let land_from_sea = touch == 0 && shore && naval && foe == a;
                if touch == 0 && !land_from_sea {
                    continue;
                }
                // Defenders fight better at home and on rough ground.
                let home = self.regions[hx.region as usize].owner as usize == o;
                let cover = match hx.terrain {
                    Terrain::Mountain => 2.2,
                    Terrain::Hills | Terrain::Jungle => 1.5,
                    Terrain::Forest => 1.25,
                    _ => 1.0,
                } * if home { 1.25 } else { 0.9 };
                let force = if foe == a { ratio } else { 1.0 / ratio };
                let push = (force / cover - 0.75).clamp(0.0, 3.0);
                let rate = push
                    * if land_from_sea {
                        0.03
                    } else {
                        0.35 * touch as f64
                    };
                if rate > 0.0 && self.rng.event(rate, dt) {
                    flips.push((x, foe as u8));
                }
            }
            for (x, o) in flips {
                self.hexes[x].owner = o;
                hit[self.hexes[x].region as usize] += 1;
            }
            let army = |i: usize| self.nations[i].soldiers / fronts[i];
            let small = army(a).min(army(b));
            for (me, them) in [(a, 1.0 / ratio), (b, ratio)] {
                let n = &mut self.nations[me];
                let lost = (small * 0.22 * them.clamp(0.3, 3.0) * dt).min(n.soldiers * 0.6);
                n.soldiers -= lost;
                n.equipment *= (-0.3 * dt / fronts[me]).exp();
                n.exhaustion = (n.exhaustion
                    + (0.06 / fronts[me] + 0.9 * lost / n.soldiers.max(1.0) * 0.15) * dt)
                    .min(1.0);
                self.wars[k].deaths += lost;
                self.turmoil.conflicts[self.wars[k].conflict as usize].deaths += lost;
                let total: f64 = self
                    .regions
                    .iter()
                    .filter(|r| r.owner == me as u8)
                    .map(|r| r.pop[0].n)
                    .sum::<f64>()
                    .max(1.0);
                for r in self.regions.iter_mut().filter(|r| r.owner == me as u8) {
                    r.pop[0].n *= 1.0 - (lost / total).min(0.5);
                }
            }
        }
        for r in &mut self.regions {
            if r.owner == NONE {
                continue;
            }
            let held = r
                .hexes
                .iter()
                .filter(|&&x| self.hexes[x as usize].owner != r.owner)
                .count();
            r.occupied = held as f64 / r.hexes.len() as f64;
            let flips = hit[r.id as usize];
            if flips > 0 {
                let harm = (flips as f64 / r.hexes.len() as f64).min(1.0);
                r.infra *= 1.0 - 0.25 * harm;
                for q in &mut r.pop {
                    q.n *= 1.0 - 0.012 * harm;
                }
                for f in &mut self.nations[r.owner as usize].firms {
                    if f.region == r.id {
                        f.capital *= 1.0 - 0.18 * harm;
                    }
                }
            }
        }
        let mut k = 0;
        while k < self.wars.len() {
            let war = &self.wars[k];
            let (a, b) = (war.attacker as usize, war.defender as usize);
            let years = self.year - war.start;
            let lost = |id: usize| {
                let mine: Vec<&Region> = self
                    .regions
                    .iter()
                    .filter(|r| r.owner == id as u8)
                    .collect();
                mine.iter().map(|r| r.occupied * r.people()).sum::<f64>()
                    / mine.iter().map(|r| r.people()).sum::<f64>().max(1.0)
            };
            let (la, lb) = (lost(a), lost(b));
            let tired = self.nations[a].exhaustion.max(self.nations[b].exhaustion);
            let rate = 0.05 + 0.7 * tired + 2.0 * (la.max(lb) - 0.25).max(0.0) + 0.02 * years;
            // Allies go home once the quarrel they joined is over.
            let done = war.cause == WarCause::Alliance
                && !self
                    .wars
                    .iter()
                    .any(|w| w.conflict == war.conflict && w.cause != WarCause::Alliance);
            let rate = rate + 0.8 * done as u8 as f64;
            if years > 0.5 && self.rng.event(rate, dt) {
                self.make_peace(k, la, lb);
            } else {
                k += 1;
            }
        }
    }

    fn make_peace(&mut self, k: usize, la: f64, lb: f64) {
        let war = self.wars.swap_remove(k);
        let (a, b) = (war.attacker as usize, war.defender as usize);
        let mut taken = [0; 2];
        for r in 0..self.regions.len() {
            let o = self.regions[r].owner as usize;
            if o != a && o != b {
                continue;
            }
            let foe = if o == a { b } else { a };
            let held = self.regions[r]
                .hexes
                .iter()
                .filter(|&&x| self.hexes[x as usize].owner as usize == foe)
                .count();
            if held * 2 > self.regions[r].hexes.len() {
                let colony = self.becomes_colony(r, o, foe);
                self.transfer(r, foe);
                self.regions[r].colony = colony;
                // Victors have always led away captives, where their law let them.
                let captive = 0.4 * self.nations[foe].p(P::Slavery);
                let x = &mut self.regions[r].enslaved;
                *x = x.max(captive);
                taken[(foe == b) as usize] += 1;
            } else if held > 0 {
                self.claim(r, o as u8);
            }
            self.regions[r].occupied = 0.0;
        }
        let (win, lose) = if lb > la { (a, b) } else { (b, a) };
        if (la - lb).abs() > 0.08 {
            let gold =
                (0.04 * self.nations[lose].flows.gdp).min(self.nations[lose].treasury.max(0.0));
            let fx = self.nations[lose].exchange / self.nations[win].exchange;
            self.nations[lose].treasury -= gold;
            self.nations[lose].base_money -= gold;
            self.nations[win].treasury += gold * fx;
            self.nations[win].base_money += gold * fx;
        }
        self.nations[a].relations[b] = -0.15;
        self.nations[b].relations[a] = -0.15;
        let deaths = war.deaths;
        let text = format!(
            "made peace with {} after {}{}. Regions taken: {} by the attacker, {} by the defender",
            self.nations[b].name,
            match (self.year - war.start).round() {
                y if y <= 1.0 => "a year".into(),
                y => format!("{y:.0} years"),
            },
            if deaths < 1000.0 {
                String::new()
            } else {
                format!(" and {:.0} thousand deaths", deaths / 1000.0)
            },
            taken[0],
            taken[1]
        );
        self.log(a as u8, EventKind::War, text);
    }

    /// Hands a region to another nation, with its people, firms and money.
    pub fn transfer(&mut self, region: usize, to: usize) {
        let from = self.regions[region].owner as usize;
        if from == to || from >= self.nations.len() {
            return;
        }
        let fx = self.nations[from].exchange / self.nations[to].exchange;
        let people: f64 = self
            .regions
            .iter()
            .filter(|r| r.owner as usize == from)
            .map(Region::people)
            .sum();
        let share = (self.regions[region].people() / people.max(1.0)).min(1.0);
        // Bank branches, their loans and a share of the public debt go with the land. Otherwise a
        // country that shrinks would be left with banks sized for its old borders.
        let old = &mut self.nations[from];
        let home: [f64; NC] = std::array::from_fn(|c| old.home_debt[c] * share);
        for c in 0..NC {
            old.home_debt[c] -= home[c];
        }
        let mut net_loans: f64 = home.iter().sum();
        let (mut branch, mut held) = (0.0, 0.0);
        for b in &mut old.banks {
            branch += b.equity * share;
            b.equity *= 1.0 - share;
            held += b.bonds * share;
            b.bonds *= 1.0 - share;
        }
        net_loans += held - branch;
        let bonds = old.debt_public * share;
        old.debt_public -= bonds;
        let lost = old.flows.split(share);
        self.nations[to].flows.absorb(&lost, fx);
        let mut moved = 0.0;
        let pops = self.regions[region].pop;
        let equity: f64 = pops.iter().map(|q| q.equity).sum();
        for q in &mut self.regions[region].pop {
            moved += q.money;
            q.money *= fx;
            q.income *= fx;
            q.step_income *= fx;
        }
        for w in &mut self.regions[region].wage {
            *w *= fx;
        }
        let mut firms = Vec::new();
        let old = &mut self.nations[from];
        let mut i = 0;
        while i < old.firms.len() {
            if old.firms[i].region as usize == region {
                let mut f = old.firms.swap_remove(i);
                if let Some(b) = old.banks.get_mut(f.bank as usize) {
                    b.loans -= f.loan;
                }
                net_loans += f.loan;
                f.loan *= fx;
                moved += f.cash;
                f.cash *= fx;
                f.cost *= fx;
                firms.push(f);
            } else {
                i += 1;
            }
        }
        old.base_money -= moved - net_loans;
        let new = &mut self.nations[to];
        new.debt_public += bonds * fx;
        if new.banks.is_empty() {
            // Nobody is left to collect, so the loans lapse.
            new.base_money += moved * fx;
            firms.iter_mut().for_each(|f| f.loan = 0.0);
        } else {
            new.base_money += (moved - net_loans) * fx;
            for c in 0..NC {
                new.home_debt[c] += home[c] * fx;
            }
            let count = new.banks.len() as f64;
            for b in &mut new.banks {
                b.equity += branch * fx / count;
                b.bonds += held * fx / count;
            }
        }
        let gained: f64 = firms.iter().map(|f| f.capital).sum::<f64>() * new.price[MACHINE];
        let units = gained / new.share_price.max(1e-9);
        for f in &mut firms {
            f.bank = if new.banks.is_empty() {
                u8::MAX
            } else {
                (region % new.banks.len()) as u8
            };
            if let Some(b) = new.banks.get_mut(f.bank as usize) {
                b.loans += f.loan;
            }
        }
        new.firms.append(&mut firms);
        for q in &mut self.regions[region].pop {
            q.equity = if equity > 0.0 {
                q.equity / equity * units
            } else {
                0.0
            };
        }
        self.nations[from].recount();
        self.nations[to].recount();
        self.claim(region, to as u8);
        self.regions[region].unrest = (self.regions[region].unrest + 0.2).min(1.0);
        if self.nations[from].capital as usize == region {
            let next = self
                .regions
                .iter()
                .filter(|r| r.owner as usize == from)
                .max_by(|a, b| a.people().total_cmp(&b.people()));
            if let Some(r) = next {
                self.nations[from].capital = r.id;
            }
        }
    }

    /// Turns regions of a nation into a new one. Returns false if the world is full.
    pub(crate) fn break_away(&mut self, from: usize, group: &[usize]) -> bool {
        let r = group[0];
        let slot = self
            .nations
            .iter()
            .position(|n| !n.alive)
            .or_else(|| (self.nations.len() < MAXN).then_some(self.nations.len()));
        let Some(slot) = slot else { return false };
        let name = self.regions[r].name.clone();
        let seed = self.rng.next_u64();
        let mut n = Self::blank_nation(slot as u8, name.clone(), seed, self.hexes.len());
        let old = &self.nations[from];
        n.tech = old.tech;
        n.frontier = old.frontier;
        n.gov = if era_of(old.tech) >= 4 {
            Gov::Democracy
        } else {
            old.gov
        };
        n.price = old.price;
        n.busy = old.busy;
        n.mood = old.mood;
        n.usual_jobless = old.usual_jobless;
        n.house_price = old.house_price;
        n.plan_price = old.price;
        n.price_index = old.price_index;
        n.deflator = old.deflator;
        n.exchange = old.exchange;
        n.policy = old.policy.clone();
        n.rules = old.rules.clone();
        n.policy_rate = old.policy_rate;
        n.known = old.known.clone();
        n.edge = old.edge.clone();
        n.edge_seen = old.edge_seen.clone();
        n.contact = old.contact;
        n.contact[slot] = true;
        n.contact[from] = true;
        n.relations[from] = -0.4;
        n.automation = old.automation;
        n.new_tasks = old.new_tasks;
        n.ai_mind = old.ai_mind;
        n.ai_body = old.ai_body;
        n.share_price = old.share_price;
        n.intensity = old.intensity;
        n.tax_effort = old.tax_effort;
        n.effort_lag = old.effort_lag;
        n.capital = r as u16;
        n.flows.education = old.flows.education;
        n.flows.health = old.flows.health;
        n.legitimacy = 0.75;
        n.guess = old.guess;
        n.cures = old.cures;
        (n.scarred, n.wary, n.felt_rate) = (old.scarred, old.wary, old.felt_rate);
        n.lobby = old.lobby;
        (n.faith, n.zeal, n.learning) = (old.faith, old.zeal, old.learning);
        if slot == self.nations.len() {
            self.nations.push(n);
        } else {
            self.nations[slot] = n;
        }
        for i in 0..self.nations.len() {
            let c = self.nations[slot].contact[i];
            self.nations[i].contact[slot] = c;
            self.nations[i].relations[slot] = if i == from { -0.4 } else { 0.1 };
            for g in 0..NG {
                self.trade[trade_ix(i, slot, g)] = 0.0;
                self.trade[trade_ix(slot, i, g)] = 0.0;
            }
        }
        for &g in group {
            self.transfer(g, slot);
            let r = &mut self.regions[g];
            r.unrest = 0.2;
            r.colony = false;
            r.culture = [0.0; MAXN];
            r.culture[slot] = 0.8;
            r.culture[from] += 0.2;
        }
        let text = format!("broke away from {}", self.nations[from].name);
        self.log(slot as u8, EventKind::Politics, text);
        true
    }

    /// Releases regions where almost nobody is left.
    fn abandon(&mut self) {
        for i in 0..self.regions.len() {
            let r = &mut self.regions[i];
            if r.owner == NONE || r.people() >= 40.0 {
                continue;
            }
            let owner = r.owner as usize;
            let mut money = 0.0;
            for q in &mut r.pop {
                money += q.money;
                *q = Pop::default();
            }
            r.employed = [0.0; NW];
            r.labor = [0.0; NW];
            r.sector_labor = [0.0; NG];
            let n = &mut self.nations[owner];
            let banks = &mut n.banks;
            n.firms.retain(|f| {
                if f.region as usize != i {
                    return true;
                }
                money += f.cash;
                if let Some(b) = banks.get_mut(f.bank as usize) {
                    b.equity -= f.loan;
                    b.loans -= f.loan;
                }
                false
            });
            n.pool += money;
            let next = self
                .regions
                .iter()
                .filter(|r| r.owner as usize == owner && r.id as usize != i);
            if n.capital as usize == i {
                if let Some(r) = next.max_by(|a, b| a.people().total_cmp(&b.people())) {
                    n.capital = r.id;
                }
            }
            let name = self.regions[i].name.clone();
            self.claim(i, NONE);
            self.log(
                owner as u8,
                EventKind::Disaster,
                format!("abandoned {name}"),
            );
        }
    }

    fn drop_dead(&mut self) {
        self.abandon();
        for i in 0..self.nations.len() {
            let has_land = self.regions.iter().any(|r| r.owner == i as u8);
            if self.nations[i].alive && !has_land {
                self.nations[i].alive = false;
                self.nations[i].firms.clear();
                self.nations[i].banks.clear();
                self.nations[i].soldiers = 0.0;
                self.drop_pacts(i);
                self.wars
                    .retain(|w| w.attacker != i as u8 && w.defender != i as u8);
                self.log(i as u8, EventKind::Politics, "ceased to exist".into());
            }
        }
    }

    /// Weather, epidemics, earthquakes, faith, and migration across borders.
    pub fn hazards(&mut self, dt: f64) {
        let heat = self.warming.max(0.0);
        for i in 0..self.regions.len() {
            if self.regions[i].owner == NONE {
                continue;
            }
            let tech = self.nations[self.regions[i].owner as usize].tech;
            let water = 1.0
                - 0.3 * has(tech, T::Irrigation) as u8 as f64
                - 0.35 * has(tech, T::Combustion) as u8 as f64;
            let shock = self.rng.normal() * 0.11 * water * dt.sqrt();
            let cold = self.cold(tech);
            let r = &mut self.regions[i];
            r.drought *= (-0.9 * dt).exp();
            let goal = 1.0 - 0.45 * r.drought * water - cold;
            r.harvest = (r.harvest + (goal - r.harvest) * ease(2.0, dt) + shock).clamp(0.35, 1.35);

            if r.plague > 0.01 {
                let medicine = 1.0
                    - 0.6 * has(tech, T::GermTheory) as u8 as f64
                    - 0.35 * has(tech, T::Antibiotics) as u8 as f64;
                let kill = 0.28 * r.plague * (1.0 - r.immunity) * medicine;
                for q in &mut r.pop {
                    q.n *= (-kill * dt).exp();
                }
                r.immunity += (1.0 - r.immunity) * 0.5 * r.plague.min(1.0) * ease(1.0, dt);
                r.plague *= (-1.1 * dt).exp();
            }
            let herd = 0.1
                + 0.25 * has(tech, T::Husbandry) as u8 as f64
                + 0.35 * (r.people() / (r.land * 6.0)).min(1.0);
            r.immunity += (herd.max(0.0) - r.immunity) * ease(0.012, dt);
        }
        // Epidemics spread along borders.
        for i in 0..self.regions.len() {
            if self.regions[i].plague < 0.25 {
                continue;
            }
            for k in 0..self.regions[i].neighbors.len() {
                let j = self.regions[i].neighbors[k] as usize;
                let rate = 1.1 * self.regions[i].plague * (1.0 - self.regions[j].immunity);
                if self.regions[j].owner != NONE
                    && self.regions[j].plague < 0.2
                    && self.rng.event(rate, dt)
                {
                    self.regions[j].plague = self.regions[i].plague * 0.85;
                }
            }
        }
        if self.frozen || self.regions.is_empty() {
            return;
        }
        if self.rng.event(0.02, dt) {
            let i = self.rng.below(self.regions.len());
            let r = &self.regions[i];
            let packed = r.people() / (r.land * 3.0);
            if r.owner != NONE && self.rng.f() < packed {
                let modern = has(self.nations[r.owner as usize].tech, T::Antibiotics);
                let strength = self.rng.range(0.4, if modern { 0.7 } else { 1.8 });
                let (owner, name) = (r.owner, r.name.clone());
                self.regions[i].plague = strength;
                self.log(
                    owner,
                    EventKind::Disaster,
                    format!("saw an epidemic break out in {name}"),
                );
            }
        }
        if self.rng.event(0.10 * (1.0 + 0.8 * heat), dt) {
            let i = self.rng.below(self.regions.len());
            if self.regions[i].owner != NONE {
                let near = self.regions[i].neighbors.clone();
                let force = self.rng.range(0.6, 1.6);
                self.regions[i].drought = force;
                for j in near {
                    self.regions[j as usize].drought = force * 0.8;
                }
                if force > 1.35 {
                    let r = &self.regions[i];
                    let text = format!("suffered a severe drought around {}", r.name);
                    self.log(r.owner, EventKind::Disaster, text);
                }
            }
        }
        if self.rng.event(0.03, dt) {
            let i = self.rng.below(self.regions.len());
            let rough = self.regions[i]
                .hexes
                .iter()
                .any(|&h| self.hexes[h as usize].terrain == Terrain::Mountain);
            let owner = self.regions[i].owner;
            if rough && owner != NONE {
                for f in &mut self.nations[owner as usize].firms {
                    if f.region as usize == i {
                        f.capital *= 0.75;
                    }
                }
                self.regions[i].infra *= 0.8;
                let text = format!("was hit by an earthquake in {}", self.regions[i].name);
                self.log(owner, EventKind::Disaster, text);
            }
        }
        if self.new_year(dt) {
            self.spread_faith();
            self.migrate_abroad();
        }
    }

    fn spread_faith(&mut self) {
        // New faiths appear in literate, populous places and spread to neighbors.
        if self.rng.f() < 0.0025 {
            let taken: Vec<bool> = (0..UNBELIEF)
                .map(|k| self.regions.iter().any(|r| r.religion[k] > 0.05))
                .collect();
            let i = self.rng.below(self.regions.len());
            let ready = self.regions[i].owner != NONE
                && has(
                    self.nations[self.regions[i].owner as usize].tech,
                    T::Writing,
                );
            if let (Some(k), true) = (taken.iter().position(|t| !t), ready) {
                self.regions[i].religion = std::array::from_fn(|x| (x == k) as u8 as f32);
                let text = format!("became the birthplace of {}", self.religions[k]);
                self.log(self.regions[i].owner, EventKind::Politics, text);
            }
        }
        let old: Vec<[f32; NRELIGION]> = self.regions.iter().map(|r| r.religion).collect();
        for r in &mut self.regions {
            for &j in &r.neighbors {
                let o = &old[j as usize];
                for k in 1..UNBELIEF {
                    // Organized faiths win converts from folk belief, not much from each other.
                    let x = 0.012 * o[k] * r.religion[0];
                    r.religion[k] += x;
                    r.religion[0] -= x;
                }
            }
        }
    }

    fn migrate_abroad(&mut self) {
        let k = self.nations.len();
        let mut living = [0.0; MAXN];
        let mut people = [0.0; MAXN];
        for r in self.regions.iter().filter(|r| r.owner != NONE) {
            for q in &r.pop {
                living[r.owner as usize] +=
                    q.living * q.n * (1.0 - 0.6 * r.unrest) * (1.0 - 0.5 * r.occupied);
                people[r.owner as usize] += q.n;
            }
        }
        for i in 0..k {
            for j in 0..k {
                let (a, b) = (&self.nations[i], &self.nations[j]);
                if i == j || !a.alive || !b.alive || !a.contact[j] || people[i] * people[j] == 0.0 {
                    continue;
                }
                let gain = (living[j] / people[j]) / (living[i] / people[i]).max(1e-6);
                let ease_of = 0.15 + 0.12 * transport_tech(a.tech);
                let share =
                    (0.0022 * b.p(P::Immigration) * ease_of * (gain.ln() - 0.35)).min(0.004);
                if share <= 0.0 || self.at_war(i as u8, j as u8) {
                    continue;
                }
                // Arrivals are at most half a percent of the host population per year.
                let share = share.min(0.005 * people[j] / people[i]);
                let fx = a.exchange / b.exchange;
                let mut crowd = [Pop::default(); 4];
                let mut cash = 0.0;
                for r in self.regions.iter_mut().filter(|r| r.owner == i as u8) {
                    for (c, x) in crowd.iter_mut().enumerate() {
                        let q = &mut r.pop[c];
                        let (n, m) = (q.n * share, q.money.max(0.0) * share);
                        q.n -= n;
                        q.money -= m;
                        x.n += n;
                        x.money += m;
                        cash += m;
                    }
                }
                self.nations[i].base_money -= cash;
                self.nations[j].base_money += cash * fx;
                // Earlier arrivals this year changed the totals, so count again.
                let hosts: f64 = self
                    .regions
                    .iter()
                    .filter(|r| r.owner == j as u8)
                    .map(Region::people)
                    .sum::<f64>()
                    .max(1e-9);
                for r in self.regions.iter_mut().filter(|r| r.owner == j as u8) {
                    let before = r.people();
                    let part = before / hosts;
                    let mut came = 0.0;
                    for (c, x) in crowd.iter().enumerate() {
                        r.pop[c].n += x.n * part;
                        r.pop[c].money += x.money * fx * part;
                        came += x.n * part;
                    }
                    let mixin = (came / (before + came).max(1.0)) as f32;
                    for (c, x) in r.culture.iter_mut().enumerate() {
                        *x += ((c == i) as u8 as f32 - *x) * mixin;
                    }
                }
            }
        }
    }
}
