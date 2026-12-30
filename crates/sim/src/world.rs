//! World setup and the main step.

use crate::economy::{modernity, transport_tech, Work};
use crate::future::{Frontier, FutureParams};
use crate::guess::Guesses;
use crate::history::History;
use crate::local::Local;
use crate::map::{self, NONE};
use crate::policy::{Gov, NP, P, POLICIES};
use crate::rng::Rng;
use crate::rules::{Ch, Effects};
use crate::stats;
use crate::tech::{has, up_to_era, ALL, T, TECHS};
use crate::timeline::Choice;
use crate::turmoil::{Chaos, Faith, Leader, Turmoil, UNBELIEF};
use crate::types::good::*;
use crate::types::*;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Start {
    StoneAge,
    Industrial,
    Modern,
    AiEra,
}

impl Start {
    pub const ALL: [Start; 4] = [
        Start::StoneAge,
        Start::Industrial,
        Start::Modern,
        Start::AiEra,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Start::StoneAge => "Stone age, 4000 BC",
            Start::Industrial => "Industrial, 1850",
            Start::Modern => "Modern, 1970",
            Start::AiEra => "AI era, 2025",
        }
    }
    fn year(self) -> f64 {
        match self {
            Start::StoneAge => -4000.0,
            Start::Industrial => 1850.0,
            Start::Modern => 1970.0,
            Start::AiEra => 2025.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Config {
    pub seed: u64,
    pub width: usize,
    pub height: usize,
    pub nations: usize,
    pub start: Start,
    pub max_firms: usize,
    pub ai: AiParams,
    /// Replays a real period instead of an invented world.
    pub history: Option<History>,
    pub future: FutureParams,
    /// How often chance strikes in invented worlds.
    pub chaos: Chaos,
    /// Multipliers on what the model can only guess. A developed start settles with the usual ones.
    pub guess: Guesses,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            seed: 1,
            width: 100,
            height: 50,
            nations: 10,
            start: Start::StoneAge,
            max_firms: 10_000,
            ai: AiParams::default(),
            history: None,
            future: FutureParams::default(),
            chaos: Chaos::default(),
            guess: Guesses::default(),
        }
    }
}

impl Config {
    /// Settings for a replay of a real period.
    pub fn replay(history: History) -> Self {
        Self {
            width: 60,
            height: 36,
            nations: 3,
            start: history.base(),
            max_firms: 3000,
            history: Some(history),
            ..Default::default()
        }
    }
}

/// Years of settling before an advanced start is shown.
const SETTLE: f64 = 45.0;
/// Income and borrowing of all levels of American government in 2025, as shares of GDP (IMF).
const RECEIPTS_2025: f64 = 0.31;
const DEFICIT_2025: f64 = 0.068;
/// Below this many firms, threads cost more than they save.
const PARALLEL_FIRMS: usize = 2500;

pub(crate) fn word(rng: &mut Rng, parts: usize) -> String {
    const A: [&str; 20] = [
        "ka", "ro", "ve", "tal", "mir", "en", "os", "ul", "bra", "sha", "li", "dor", "an", "qui",
        "ze", "tor", "ma", "is", "go", "fen",
    ];
    let s: String = (0..parts).map(|_| A[rng.below(A.len())]).collect();
    s[..1].to_uppercase() + &s[1..]
}

/// What decides how a developed world settles. Assumptions about the future do not.
type Past = (u64, [usize; 4], Start, Option<History>);
type Slot = Arc<OnceLock<World>>;

/// Settled worlds kept in memory. One takes about a megabyte.
const KEPT: usize = 400;

/// The slot for a past, filled by whoever asks first.
fn settled(key: Past) -> Slot {
    static WORLDS: Mutex<Option<HashMap<Past, Slot>>> = Mutex::new(None);
    let mut all = WORLDS.lock().unwrap_or_else(|e| e.into_inner());
    let all = all.get_or_insert_with(HashMap::new);
    if all.len() >= KEPT && !all.contains_key(&key) {
        all.clear();
    }
    all.entry(key).or_default().clone()
}

impl World {
    /// Builds a world. Developed starts need decades of settling, which is done once per seed and
    /// shared by every scenario for AI, the future and chance.
    pub fn new(cfg: &Config) -> World {
        if cfg.start == Start::StoneAge {
            let mut w = Self::build(cfg);
            w.assume(cfg.guess);
            return w;
        }
        let sizes = [cfg.width, cfg.height, cfg.nations, cfg.max_firms];
        let slot = settled((cfg.seed, sizes, cfg.start, cfg.history));
        let past = Config {
            ai: AiParams::default(),
            future: FutureParams::default(),
            chaos: Chaos::default(),
            guess: Guesses::default(),
            ..*cfg
        };
        let mut w = slot.get_or_init(|| Self::build(&past)).clone();
        (w.ai, w.future, w.chaos) = (cfg.ai, cfg.future, cfg.chaos);
        w.assume(cfg.guess);
        if cfg.history.is_none() {
            w.stir(cfg.seed);
        }
        w
    }

    /// Puts other guesses in place of the usual ones in every nation.
    pub fn assume(&mut self, guess: Guesses) {
        for n in &mut self.nations {
            n.guess = guess;
        }
    }

    fn build(cfg: &Config) -> World {
        let mut rng = Rng::new(cfg.seed);
        let gen = map::generate(cfg.width, cfg.height, cfg.seed, &mut rng);
        let hexes = gen.hexes;
        let regions: Vec<Region> = gen
            .regions
            .into_iter()
            .enumerate()
            .map(|(id, s)| {
                let sum = |f: &dyn Fn(&map::Hex) -> f32| {
                    s.hexes
                        .iter()
                        .map(|&h| f(&hexes[h as usize]) as f64)
                        .sum::<f64>()
                };
                let forest = sum(&|h| match h.terrain {
                    map::Terrain::Forest | map::Terrain::Jungle => 1.0,
                    map::Terrain::Grassland | map::Terrain::Hills => 0.3,
                    map::Terrain::Desert | map::Terrain::Mountain => 0.02,
                    _ => 0.15,
                });
                let mut religion = [0.0; NRELIGION];
                religion[0] = 1.0;
                Region {
                    id: id as u16,
                    owner: NONE,
                    name: word(&mut rng, 3),
                    neighbors: s.neighbors,
                    city: s.city,
                    coastal: s.coastal,
                    land: sum(&|h| h.fertility) * 11_000.0 + 300.0,
                    forest_max: forest,
                    forest,
                    ore: sum(&|h| h.ore),
                    coal: sum(&|h| h.coal),
                    oil: sum(&|h| h.oil),
                    precious: sum(&|h| h.precious),
                    soil: 1.0,
                    infra: 0.0,
                    pop: Default::default(),
                    wage: [2.0, 3.0, 4.0, 6.0],
                    employed: [0.0; NW],
                    labor: [0.0; NW],
                    sector_labor: [0.0; NG],
                    literacy: 0.02,
                    unrest: 0.1,
                    harvest: 1.0,
                    drought: 0.0,
                    plague: 0.0,
                    immunity: 0.1,
                    occupied: 0.0,
                    culture: [0.0; MAXN],
                    religion,
                    natives: sum(&|h| h.fertility) * 250.0,
                    colony: false,
                    enslaved: 0.0,
                    hexes: s.hexes,
                }
            })
            .collect();
        let cultures = (0..MAXN)
            .map(|_| Culture {
                name: word(&mut rng, 2),
                thrift: rng.f(),
                openness: rng.f(),
                tradition: rng.f(),
                militarism: rng.f(),
            })
            .collect();
        let religions = (0..NRELIGION)
            .map(|i| {
                if i == 0 {
                    "Folk belief".into()
                } else if i == UNBELIEF {
                    "No religion".into()
                } else {
                    word(&mut rng, 2) + "ism"
                }
            })
            .collect();
        // A generator of its own, so that maps and names do not depend on it.
        let mut dice = Rng::new(cfg.seed ^ 0xFA17);
        let faiths = (0..NRELIGION)
            .map(|_| Faith {
                zeal: dice.f(),
                tolerance: dice.f(),
                learning: dice.f(),
            })
            .collect();
        let mut w = World {
            width: cfg.width,
            height: cfg.height,
            year: cfg.history.map_or(cfg.start.year(), |h| h.span().0),
            hexes,
            regions,
            nations: Vec::new(),
            cultures,
            religions,
            wars: Vec::new(),
            trade: vec![0.0; MAXN * MAXN * NG],
            ai: cfg.ai,
            ai_mind: 0.0,
            ai_body: 0.0,
            co2: 0.0,
            warming: 0.0,
            max_firms: cfg.max_firms,
            rng,
            frozen: false,
            history: cfg.history,
            chaos: cfg.chaos,
            turmoil: Turmoil {
                faiths,
                ..Default::default()
            },
            future: cfg.future,
            frontier: Frontier::default(),
            events: Vec::new(),
            scratch: Vec::new(),
            groups: Vec::new(),
        };
        w.place_nations(cfg);
        w
    }

    pub fn blank_nation(id: u8, name: String, seed: u64, hexes: usize) -> Nation {
        let (policy, overrides) = Nation::empty_policies();
        Nation {
            id,
            alive: true,
            name,
            gov: Gov::Tribe,
            capital: 0,
            rng: Rng::new(seed),
            tech: 0,
            frontier: 0.0,
            researching: None,
            progress: 0.0,
            price: [1.0; NG],
            fill: [1.0; NG],
            price_index: 1.0,
            deflator: 1.0,
            inflation: 0.0,
            pay_trend: 0.0,
            policy_rate: 0.05,
            seen_output: 0.0,
            usual_growth: 0.02,
            exchange: 1.0,
            firms: Vec::new(),
            tally: Tally::default(),
            banks: Vec::new(),
            panic: 0.0,
            mood: 1.0,
            scarred: 0.0,
            wary: 0.0,
            felt_rate: 0.015,
            usual_jobless: 0.05,
            home_debt: [0.0; NC],
            house_price: 1.0,
            house_trend: 0.0,
            clean: 0.0,
            implants: [0.0; NC],
            long_life: 0.0,
            space_ore: 0.0,
            busy: [1.0; NG],
            credit_seen: 0.0,
            shocks: Vec::new(),
            local: None,
            rules: Effects::default(),
            pool: 0.0,
            importer_cash: 0.0,
            treasury: 0.0,
            debt_public: 0.0,
            debt_central: 0.0,
            glut: 0.3,
            past_output: 0.0,
            shifts: [1.0; NG],
            missed_interest: false,
            base_money: 0.0,
            fund_equity: 0.0,
            import_stock: [0.0; NG],
            variety: 1.0,
            policy,
            scripted: vec![None; NP],
            overrides,
            gov_age: 0.0,
            legitimacy: 0.6,
            leader: Leader::default(),
            pacts: 0,
            guess: Default::default(),
            spur: 0.0,
            cures: 0.0,
            lobby: 0.0,
            faith: 0,
            zeal: 0.0,
            learning: 0.0,
            hype: 0.0,
            nerves: 0.0,
            automation: [[0.0; NW]; NG],
            new_tasks: [[0.0; NW]; NG],
            ai_mind: 0.0,
            ai_body: 0.0,
            known: vec![0; hexes.div_ceil(64)],
            edge: Vec::new(),
            edge_seen: vec![0; hexes.div_ceil(64)],
            contact: [false; MAXN],
            relations: [0.0; MAXN],
            soldiers: 0.0,
            equipment: 0.0,
            exhaustion: 0.0,
            plan_price: [1.0; NG],
            share_price: 1.0,
            intensity: [1.0; NG],
            typical_capital: 0.0,
            tax_effort: 1.0,
            effort_lag: 1.0,
            log: Vec::new(),
            flows: Flows::default(),
            stats: Vec::new(),
        }
    }

    fn place_nations(&mut self, cfg: &Config) {
        let want = cfg.nations.clamp(1, MAXN);
        // Homelands are fertile and spread out.
        let mut homes: Vec<usize> = Vec::new();
        let mut order: Vec<usize> = (0..self.regions.len()).collect();
        order.sort_by(|&a, &b| self.regions[b].land.total_cmp(&self.regions[a].land));
        order.truncate(
            (self.regions.len() * 2 / 3)
                .max(want)
                .min(self.regions.len()),
        );
        while homes.len() < want.min(order.len()) {
            let far = |i: usize| {
                homes
                    .iter()
                    .map(|&h| {
                        let (a, b) = (self.regions[h].city, self.regions[i].city);
                        map::distance(a as usize, b as usize, self.width)
                    })
                    .fold(self.width as f64 * 0.3, f64::min)
                    * self.regions[i].land.powf(0.35)
            };
            let best = order
                .iter()
                .copied()
                .filter(|i| !homes.contains(i))
                .max_by(|&a, &b| far(a).total_cmp(&far(b)));
            match best {
                Some(b) => homes.push(b),
                None => break,
            }
        }
        for (i, &home) in homes.iter().enumerate() {
            let name = word(&mut self.rng, 2) + "ia";
            let seed = self.rng.next_u64();
            let mut n = Self::blank_nation(i as u8, name, seed, self.hexes.len());
            n.capital = home as u16;
            n.contact[i] = true;
            self.nations.push(n);
            self.claim(home, i as u8);
        }
        match cfg.start {
            Start::StoneAge => {
                for (i, &home) in homes.iter().enumerate() {
                    let r = &mut self.regions[home];
                    let people = r.land * 0.9;
                    r.pop[0].n = people * 0.93;
                    r.pop[1].n = people * 0.05;
                    r.pop[4].n = people * 0.02;
                    r.culture = [0.0; MAXN];
                    r.culture[i] = 1.0;
                    for h in self.regions[home].hexes.clone() {
                        self.nations[i].reveal(h as usize, self.width, self.height);
                    }
                    self.fund(i, 0.7);
                }
            }
            start => {
                self.advanced(start);
                self.start_replay();
            }
        }
        self.refresh_stats();
    }

    /// Gives each person starting money and shares, and matches it with base money.
    fn fund(&mut self, i: usize, per_head: f64) {
        let mut total = 0.0;
        for r in self.regions.iter_mut().filter(|r| r.owner == i as u8) {
            for (c, q) in r.pop.iter_mut().enumerate() {
                q.money = q.n * per_head * [0.7, 1.0, 1.5, 2.5, 8.0][c];
                q.equity = q.n * [0.02, 0.05, 0.15, 0.5, 8.0][c];
                q.income = q.money * 1.5;
                q.living = 1.2;
                q.food = 1.0;
                total += q.money;
            }
        }
        let n = &mut self.nations[i];
        n.pool = total * 0.5;
        n.treasury = total * 0.05;
        n.base_money = total * 1.55;
        n.flows.gdp = total;
        n.flows.revenue = total * 0.1;
    }

    /// Fills the world with an already developed society, then lets it settle.
    fn advanced(&mut self, start: Start) {
        let (era, density, literacy, infra) = match start {
            Start::Industrial => (3, 5.0, 0.35, 0.6),
            Start::Modern => (4, 14.0, 0.75, 2.0),
            _ => (5, 26.0, 0.93, 3.5),
        };
        let mut bits = up_to_era(era);
        if start == Start::Industrial {
            for t in [T::Steam, T::Factory, T::Railways] {
                bits |= 1 << t as usize;
            }
        }
        if start == Start::Modern {
            for t in [
                T::Combustion,
                T::MassProduction,
                T::Radio,
                T::Antibiotics,
                T::Fiat,
            ] {
                bits |= 1 << t as usize;
            }
        }
        if start == Start::AiEra {
            bits |= 1 << T::MachineLearning as usize;
        }
        if let Some(h) = self.history {
            bits = h.tech();
        }
        for r in 0..self.regions.len() {
            if self.regions[r].owner != NONE {
                continue;
            }
            let near = (0..self.nations.len()).min_by(|&a, &b| {
                let d = |n: usize| {
                    let c = self.regions[self.nations[n].capital as usize].city as usize;
                    map::distance(c, self.regions[r].city as usize, self.width)
                };
                d(a).total_cmp(&d(b))
            });
            if let Some(n) = near {
                self.claim(r, n as u8);
            }
        }
        let count = self.regions.len();
        for r in &mut self.regions {
            let people = r.land * density * self.rng.range(0.7, 1.3);
            let mix = match start {
                Start::Industrial => [0.76, 0.17, 0.025, 0.02, 0.025],
                Start::Modern => [0.45, 0.30, 0.13, 0.095, 0.025],
                _ => [0.30, 0.29, 0.19, 0.19, 0.03],
            };
            for c in 0..NC {
                r.pop[c].n = people * mix[c];
            }
            r.culture = [0.0; MAXN];
            r.culture[r.owner as usize] = 1.0;
            r.literacy = literacy;
            r.infra = infra;
            r.immunity = 0.7;
            r.natives = 0.0;
        }
        if self.history == Some(History::Today) {
            let mut mine: Vec<&mut Region> =
                self.regions.iter_mut().filter(|r| r.owner == 0).collect();
            let local = Local::new(&mut mine, self.width, count, self.rng.next_u64());
            self.nations[0].local = Some(Box::new(local));
        }
        let govs: &[Gov] = match start {
            Start::Industrial => &[Gov::Monarchy, Gov::Republic, Gov::Monarchy, Gov::Democracy],
            _ => &[
                Gov::Democracy,
                Gov::Authoritarian,
                Gov::Democracy,
                Gov::Command,
                Gov::Democracy,
            ],
        };
        let alive = self.nations.len();
        for i in 0..alive {
            let n = &mut self.nations[i];
            n.tech = bits;
            n.gov = govs[i % govs.len()];
            n.known.iter_mut().for_each(|k| *k = u64::MAX);
            n.contact = std::array::from_fn(|j| j < alive);
            n.gov_age = 20.0;
            for &t in ALL {
                if has(bits, t) && TECHS[t as usize].era >= 4 {
                    n.frontier += 0.35;
                }
            }
            self.fund(i, 1.0);
        }
        let quota = self.quotas();
        for i in 0..alive {
            let mut regs: Vec<Region> = Vec::new();
            for r in &self.regions {
                if r.owner == i as u8 {
                    regs.push(r.clone());
                }
            }
            self.nations[i].seed_firms(&mut regs, quota[i]);
            for r in regs {
                let id = r.id as usize;
                self.regions[id] = r;
            }
        }
        let year = self.year;
        // The economy settles under the policies in force at the start.
        self.follow_script(f64::MIN, year);
        self.frozen = true;
        self.year = year - SETTLE;
        while self.year < year - 1e-6 {
            self.step();
        }
        self.frozen = false;
        self.year = year;
        self.events.clear();
        (self.co2, self.warming) = match start {
            Start::Industrial => (5.0, 0.0),
            Start::Modern => (45.0, 0.3),
            _ => (145.0, 1.3),
        };
        if start == Start::AiEra {
            // About 15% of energy, after two decades of fast growth.
            self.frontier.clean_made = 1.2;
            for n in &mut self.nations {
                n.clean = 0.15;
            }
            self.ai_mind = 0.12;
            self.ai_body = 0.05;
        }
    }

    /// Applies what is dated from `from` up to but not including `to`.
    fn follow_script(&mut self, from: f64, to: f64) {
        let Some(h) = self.history else { return };
        let edge = if from == f64::MIN {
            to + 1e-6
        } else {
            to - 1e-6
        };
        for &(year, choice) in h.script() {
            if year < from - 1e-6 || year >= edge {
                continue;
            }
            match choice {
                Choice::Policy {
                    nation,
                    policy,
                    value,
                } => self.nations[nation as usize].scripted[policy as usize] = value,
                other => other.apply(self),
            }
        }
    }

    fn start_replay(&mut self) {
        let Some(h) = self.history else { return };
        let n = &mut self.nations[0];
        n.name = h.country().into();
        n.gov = Gov::Democracy;
        // Banks may hold part of the debt already.
        let banks: f64 = n.banks.iter().map(|b| b.bonds).sum();
        n.debt_public = (h.debt() * n.flows.gdp - banks).max(0.0);
        n.debt_central = 0.0;
        // Settling can leave the state with idle cash that no real treasury held.
        let extra = (n.treasury - 0.1 * n.flows.revenue).max(0.0);
        n.treasury -= extra;
        n.base_money -= extra;
        if h != History::Today {
            return;
        }
        // Tax law stays as it is from here on, and whatever it does not cover is borrowed. The rates
        // were set for the debts of the years before, so they are fitted to what America collects.
        let fit = RECEIPTS_2025 * n.flows.gdp / n.flows.revenue.max(1e-9);
        n.flows.revenue *= fit;
        n.flows.spending = n.flows.revenue + DEFICIT_2025 * n.flows.gdp;
        for p in [
            P::IncomeTax,
            P::ProfitTax,
            P::SalesTax,
            P::LandTax,
            P::WealthTax,
            P::CarbonTax,
        ] {
            let d = &POLICIES[p as usize];
            n.policy[p as usize] = (n.p(p) * fit).clamp(d.min, d.max);
            n.scripted[p as usize] = Some(n.p(p));
        }
        n.scripted[P::Deficit as usize] = Some(0.0);
        n.policy_rate = 0.042;
        n.usual_jobless = n.flows.jobless
            / self
                .regions
                .iter()
                .filter(|r| r.owner == 0)
                .flat_map(|r| r.labor)
                .sum::<f64>()
                .max(1.0);
        self.frontier.clean_made = 1.2;
        let regs: Vec<Region> = self
            .regions
            .iter()
            .filter(|r| r.owner == 0)
            .cloned()
            .collect();
        self.nations[0].start_local(&regs);
    }

    pub fn claim(&mut self, region: usize, nation: u8) {
        self.regions[region].owner = nation;
        for &h in &self.regions[region].hexes {
            self.hexes[h as usize].owner = nation;
        }
    }

    /// Step length in years. It shortens as the leading economy speeds up.
    pub fn dt(&self) -> f64 {
        let any = |t: T| self.nations.iter().any(|n| n.alive && has(n.tech, t));
        if any(T::MassProduction) {
            1.0 / 12.0
        } else if any(T::Steam) {
            0.25
        } else {
            1.0
        }
    }

    pub fn log(&mut self, nation: u8, kind: EventKind, text: String) {
        self.events.push(Event {
            year: self.year,
            nation,
            kind,
            text,
        });
    }

    fn quotas(&self) -> [usize; MAXN] {
        let mut people = [0.0; MAXN];
        let mut regions = [0usize; MAXN];
        for r in self.regions.iter().filter(|r| r.owner != NONE) {
            people[r.owner as usize] += r.people();
            regions[r.owner as usize] += 1;
        }
        let total: f64 = people.iter().sum::<f64>().max(1.0);
        std::array::from_fn(|i| match self.nations.get(i) {
            Some(n) if n.alive => {
                let m = modernity(n.tech);
                let full = self.max_firms as f64 * people[i] / total;
                let early = 14.0 + regions[i] as f64 * 5.0;
                (early.min(full) + (full - early).max(0.0) * m.powf(1.3)) as usize
            }
            _ => 0,
        })
    }

    /// Advances the world by one step and returns its length in years.
    pub fn step(&mut self) -> f64 {
        let dt = self.dt();
        if let (Some(h), false) = (self.history, self.frozen) {
            self.follow_script(self.year, self.year + dt);
            for n in &mut self.nations {
                let trend = match h {
                    History::Today => self.future.progress,
                    _ => h.trend(),
                };
                n.frontier += trend / 1.06f64.ln() * dt;
            }
        } else if !self.frozen {
            self.explore(dt);
            self.diplomacy(dt);
            self.turmoil(dt);
            self.empires(dt);
            self.fight(dt);
        }
        self.hazards(dt);
        self.climate(dt);
        if !self.frozen {
            for n in self.nations.iter_mut().filter(|n| n.alive) {
                n.feel_rules(dt);
            }
        }
        self.advance_ai(dt);
        if !self.frozen {
            self.advance_future(dt);
        }

        let cx = Ctx {
            year: self.year,
            dt,
            ai: self.ai,
            warming: self.warming,
            future: self.future,
            frontier: self.frontier,
            frozen: self.frozen,
            wild: self.wild(),
            firm_size: match self.history {
                Some(_) => self.max_firms as f64 / 3000.0,
                None => self.max_firms as f64 / 10_000.0,
            },
            quota: self.quotas(),
        };
        let count = self.regions.len();
        // Regions move into one list per nation and back, with unowned land in the last list. The
        // lists are kept between steps to save allocations.
        let mut lists = std::mem::take(&mut self.groups);
        lists.resize_with(self.nations.len() + 1, Vec::new);
        let last = self.nations.len();
        let order: Vec<usize> = self
            .regions
            .iter()
            .map(|r| (r.owner as usize).min(last))
            .collect();
        for r in self.regions.drain(..) {
            lists[(r.owner as usize).min(last)].push(r);
        }
        let groups = &mut lists[..last];
        // A batch of worlds already keeps every core busy.
        let wide = rayon::current_thread_index().is_none()
            && self.nations.iter().map(|n| n.firms.len()).sum::<usize>() > PARALLEL_FIRMS;

        let run = |(n, regs): (&mut Nation, &mut Vec<Region>)| n.produce(regs, &cx, count);
        let mut works: Vec<Work> = if wide {
            self.nations
                .par_iter_mut()
                .zip(groups.par_iter_mut())
                .map(run)
                .collect()
        } else {
            self.nations
                .iter_mut()
                .zip(groups.iter_mut())
                .map(run)
                .collect()
        };

        self.trade_goods(groups, &mut works, dt);

        let (cultures, wars, warming) = (&self.cultures, &self.wars, self.warming);
        let launch_cost = self.frontier.launch_cost;
        let run = |((n, regs), work): ((&mut Nation, &mut Vec<Region>), Work)| {
            if !n.alive || regs.is_empty() {
                return;
            }
            let at_war = wars
                .iter()
                .any(|w| w.attacker == n.id || w.defender == n.id);
            n.market(regs, &cx, work);
            n.run_debt(regs, dt);
            n.govern(regs, at_war, &cx);
            n.live(regs, &cultures[n.id as usize], dt);
            if !cx.frozen {
                n.run_local(
                    regs,
                    &cx.ai,
                    &cx.future,
                    cx.frontier.clean_cost,
                    cx.year,
                    dt,
                );
            }
            n.stats = stats::measure(n, regs, warming, launch_cost);
        };
        if wide {
            self.nations
                .par_iter_mut()
                .zip(groups.par_iter_mut())
                .zip(works)
                .for_each(run);
        } else {
            self.nations
                .iter_mut()
                .zip(groups.iter_mut())
                .zip(works)
                .for_each(run);
        }

        if !self.frozen && self.history.is_none() {
            self.research(groups, dt);
        }
        let mut parts: Vec<_> = lists.iter_mut().map(|g| g.drain(..)).collect();
        self.regions
            .extend(order.iter().filter_map(|&at| parts[at].next()));
        drop(parts);
        self.groups = lists;

        for i in 0..self.nations.len() {
            for (kind, text) in std::mem::take(&mut self.nations[i].log) {
                self.log(i as u8, kind, text);
            }
        }
        self.year += dt;
        dt
    }

    fn research(&mut self, groups: &[Vec<Region>], dt: f64) {
        let tech: Vec<u64> = self
            .nations
            .iter()
            .map(|n| if n.alive { n.tech } else { 0 })
            .collect();
        for (n, regs) in self.nations.iter_mut().zip(groups) {
            if !n.alive || regs.is_empty() {
                continue;
            }
            let people: f64 = regs.iter().map(Region::people).sum::<f64>().max(1.0);
            let literacy = regs.iter().map(|r| r.literacy * r.people()).sum::<f64>() / people;
            let contact = n.contact;
            let id = n.id as usize;
            let peers: Vec<u64> = (0..tech.len())
                .filter(|&j| j != id && contact[j] && tech[j] != 0)
                .map(|j| tech[j])
                .collect();
            // Before railways and steamships an idea travels only as far as many neighbors carry it.
            // After that a single leader is enough to learn from.
            let ways = peers.iter().map(|&t| transport_tech(t)).fold(0.0, f64::max);
            let reach = 0.8 * ((ways - 0.85) / 1.5).clamp(0.0, 1.0);
            let known = |t: usize| {
                if peers.is_empty() {
                    return 0.0;
                }
                let k = peers.iter().filter(|&&b| b >> t & 1 == 1).count() as f64;
                let common = (k / peers.len() as f64).sqrt();
                if k > 0.0 {
                    common + (1.0 - common) * reach
                } else {
                    0.0
                }
            };
            n.research(people, literacy, &self.cultures[id], &known, dt);
        }
    }

    fn advance_ai(&mut self, dt: f64) {
        let mut mind = false;
        let mut body = false;
        let mut push = 0.0f64;
        for n in self.nations.iter().filter(|n| n.alive) {
            if has(n.tech, T::MachineLearning) {
                mind = true;
                push = push.max(n.flows.sector[COMPUTE] / n.flows.gdp.max(1e-6));
            }
            body |= has(n.tech, T::Robotics);
        }
        // The frontier moves where the computers are, so rules count by the size of each industry.
        let (mut size, mut rules) = (1e-9, 0.0);
        for n in self.nations.iter().filter(|n| n.alive) {
            size += n.flows.sector[COMPUTE];
            rules += n.flows.sector[COMPUTE] * n.rules.times(Ch::AiProgress);
        }
        let rules = if rules > 0.0 { rules / size } else { 1.0 };
        let ceiling = self.ai.ceiling;
        if mind && !self.frozen {
            let boost = 0.8 + (push * 12.0).min(0.8);
            let x = self.ai_mind.max(0.02);
            self.ai_mind +=
                (0.14 * self.ai.mind_speed * rules * boost * x * (ceiling - x)).max(0.0) * dt;
            let y = self.ai_body.max(0.01);
            let help = if body { 1.0 } else { 0.35 } * (0.6 + self.ai_mind);
            self.ai_body +=
                (0.12 * self.ai.body_speed * rules.sqrt() * help * y * (ceiling - y)).max(0.0) * dt;
        }
        for n in &mut self.nations {
            let lag = if has(n.tech, T::MachineLearning) {
                1.0
            } else {
                0.0
            };
            n.ai_mind += (self.ai_mind * lag - n.ai_mind) * ease(0.6, dt);
            n.ai_body += (self.ai_body * lag - n.ai_body) * ease(0.6, dt);
        }
    }

    fn climate(&mut self, dt: f64) {
        let emissions: f64 = self
            .nations
            .iter()
            .filter(|n| n.alive)
            .map(|n| n.flows.emissions)
            .sum();
        if !self.frozen {
            self.co2 += (emissions * crate::PPM_PER_ENERGY - self.co2 * 0.004) * dt;
        }
        let goal = 3.0 * (1.0 + self.co2.max(0.0) / 280.0).log2();
        self.warming += (goal - self.warming) * ease(0.03, dt);
        self.turmoil.chill *= (-0.6 * dt).exp();
    }

    pub fn refresh_stats(&mut self) {
        for i in 0..self.nations.len() {
            let regs: Vec<Region> = self
                .regions
                .iter()
                .filter(|r| r.owner == i as u8)
                .cloned()
                .collect();
            self.nations[i].stats = stats::measure(
                &self.nations[i],
                &regs,
                self.warming,
                self.frontier.launch_cost,
            );
        }
    }

    pub fn set_policy(&mut self, nation: u8, p: P, value: Option<f64>) {
        if let Some(n) = self.nations.get_mut(nation as usize) {
            debug_assert_eq!(n.overrides.len(), NP);
            n.overrides[p as usize] = value;
        }
    }

    /// Largest relative gap between money that exists and money that was issued.
    pub fn money_error(&self) -> f64 {
        self.nations
            .iter()
            .filter(|n| n.alive && self.regions.iter().any(|r| r.owner == n.id))
            .map(|n| {
                let held = n.money(&self.regions);
                (held - n.money_issued()).abs() / held.abs().max(1.0)
            })
            .fold(0.0, |a, b| {
                if a.is_nan() || b.is_nan() {
                    f64::NAN
                } else {
                    a.max(b)
                }
            })
    }
}
