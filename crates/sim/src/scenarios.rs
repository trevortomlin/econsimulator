//! Ready-made stories to compare with the same world where they do not happen.

use crate::future::FutureParams;
use crate::history::History;
use crate::policy::P;
use crate::stats::{world, Fmt, S};
use crate::timeline::{Choice, Timeline};
use crate::turmoil::{Chaos, Happening as H};
use crate::types::*;
use crate::world::{Config, Start};
use rayon::prelude::*;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

/// The world a scenario plays in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Base {
    Ancient,
    Industrial,
    Modern,
    Ai,
    America,
}

impl Base {
    pub const ALL: [Base; 5] = [
        Base::America,
        Base::Ai,
        Base::Modern,
        Base::Industrial,
        Base::Ancient,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Base::Ancient => "Stone age world",
            Base::Industrial => "World of 1850",
            Base::Modern => "World of 1970",
            Base::Ai => "World of 2025",
            Base::America => "America today",
        }
    }
    pub fn config(self, seed: u64) -> Config {
        let start = match self {
            Base::America => {
                let mut c = Config::replay(History::Today);
                c.seed = seed;
                return c;
            }
            Base::Ancient => Start::StoneAge,
            Base::Industrial => Start::Industrial,
            Base::Modern => Start::Modern,
            Base::Ai => Start::AiEra,
        };
        Config {
            seed,
            start,
            ..Config::default()
        }
    }
    /// Year in which the story parts from the usual course.
    pub fn split(self) -> f64 {
        match self {
            Base::Ancient => 1.0,
            Base::Industrial => 1860.0,
            Base::Modern => 1975.0,
            Base::Ai | Base::America => 2027.0,
        }
    }
    /// Years after the split at which results are read: soon and late.
    pub fn horizons(self) -> [f64; 2] {
        match self {
            Base::Ancient => [20.0, 150.0],
            Base::Industrial => [5.0, 40.0],
            Base::Modern => [3.0, 25.0],
            Base::Ai | Base::America => [15.0, 30.0],
        }
    }
}

/// One thing that happens in a scenario.
#[derive(Clone, Copy, Debug)]
pub enum Move {
    /// A policy of the first nation.
    Set(P, f64),
    /// The same policy in every nation.
    All(P, f64),
    /// An event in the first nation, or in the largest one if that is gone.
    Do(H),
    /// The same event in every nation.
    Every(H),
    Shock(ShockKind, f64, f64),
    Ai(AiParams),
    /// A field of [`FutureParams`] by index.
    Future(usize, f64),
    Chaos(Chaos),
}
use Move::*;

pub struct Scenario {
    pub group: &'static str,
    pub name: &'static str,
    pub note: &'static str,
    pub base: Base,
    /// Years after the split, and what happens then.
    pub moves: &'static [(f64, Move)],
}

const fn story(
    group: &'static str,
    base: Base,
    name: &'static str,
    note: &'static str,
    moves: &'static [(f64, Move)],
) -> Scenario {
    Scenario {
        group,
        name,
        note,
        base,
        moves,
    }
}

/// AI replaces most office work by about 2045.
const OFFICE: AiParams = AiParams::PRESETS[2].1;
/// Robots follow about ten years later.
const ROBOTS: AiParams = AiParams::PRESETS[3].1;
const FAST: AiParams = AiParams::of([4.0, 0.5, 0.97, 4.0, 0.5, 1.0, 0.2, 0.8]);
const ALL_JOBS: AiParams = AiParams::of([3.0, 4.0, 1.0, 4.0, 0.4, 1.0, 0.0, 0.9]);
const STALL: AiParams = AiParams::of([0.5, 0.2, 0.25, 0.5, 1.5, 1.5, 1.0, 0.5]);
const JOB_RICH: AiParams = AiParams::of([1.8, 0.3, 0.95, 1.8, 0.7, 1.0, 2.0, 0.7]);
const NO_NEW: AiParams = AiParams::of([1.8, 0.3, 0.95, 1.8, 0.7, 1.0, 0.0, 0.7]);
const ONE_OWNER: AiParams = AiParams::of([1.8, 0.3, 0.95, 1.8, 0.7, 1.0, 0.3, 1.0]);
const HUNGRY: AiParams = AiParams::of([1.8, 0.3, 0.95, 1.8, 2.5, 5.0, 0.3, 0.7]);
const SHARED: AiParams = AiParams {
    capture: 0.3,
    ..OFFICE
};
const PEACEFUL: Chaos = Chaos {
    war: 0.0,
    ..Chaos::all(1.0)
};

const AI: &str = "AI and work";
const ANSWER: &str = "Answers to AI";
const WAR: &str = "War and peace";
const FAITH: &str = "Faith";
const EMPIRE: &str = "Empire and slavery";
const REVOLT: &str = "Rebellion and rulers";
const NATURE: &str = "Nature";
const CROWD: &str = "Crowds and money";
const MIX: &str = "Everything at once";

#[rustfmt::skip]
pub const SCENARIOS: &[Scenario] = &[
    story(AI, Base::America, "No more AI progress", "AI stays as good as it is.", &[(0.0, Ai(AiParams::PRESETS[0].1))]),
    story(AI, Base::America, "AI disappoints", "Firms find few uses, and the shares crash in the third year.", &[(0.0, Ai(STALL)), (3.0, Do(H::Crash))]),
    story(AI, Base::America, "Office work replaced", "Most clerical and professional tasks are done by AI around 2045.", &[(0.0, Ai(OFFICE))]),
    story(AI, Base::America, "Office work gone in ten years", "The same, twice as fast.", &[(0.0, Ai(FAST))]),
    story(AI, Base::America, "Office AI, competition shares the gains", "Rivals undercut each other, so most gains go to prices and pay.", &[(0.0, Ai(SHARED))]),
    story(AI, Base::America, "Office AI, no new jobs", "No new kinds of work appear.", &[(0.0, Ai(NO_NEW))]),
    story(AI, Base::America, "Office AI, many new jobs", "New kinds of work appear twice as fast as in the past.", &[(0.0, Ai(JOB_RICH))]),
    story(AI, Base::America, "Office AI, one owner", "A few people own all of the AI.", &[(0.0, Ai(ONE_OWNER)), (0.0, Set(P::Antitrust, 0.0))]),
    story(AI, Base::America, "Office AI, dear power", "AI needs five times the power and costs more.", &[(0.0, Ai(HUNGRY))]),
    story(AI, Base::America, "Office and physical work", "Robots follow about ten years after office AI.", &[(0.0, Ai(ROBOTS))]),
    story(AI, Base::America, "All work replaced", "Fast AI and fast robots, and no new jobs.", &[(0.0, Ai(ALL_JOBS))]),
    story(AI, Base::America, "Office AI and a crash", "A financial crisis hits while offices empty.", &[(0.0, Ai(OFFICE)), (8.0, Do(H::Crash)), (8.0, Shock(ShockKind::BankLosses, 0.08, 2.0))]),

    story(ANSWER, Base::America, "Basic income", "Office AI, and everybody gets 20% of income per person.", &[(0.0, Ai(OFFICE)), (5.0, Set(P::Ubi, 0.20))]),
    story(ANSWER, Base::America, "Job guarantee", "Office AI, and the state hires whoever is out of work.", &[(0.0, Ai(OFFICE)), (5.0, Set(P::JobGuarantee, 0.9))]),
    story(ANSWER, Base::America, "Wage subsidy", "Office AI, and the state pays 25% of the cost of human work.", &[(0.0, Ai(OFFICE)), (5.0, Set(P::WageSubsidy, 0.25))]),
    story(ANSWER, Base::America, "Public wealth fund", "Office AI, and 2% of all shares go to the public each year.", &[(0.0, Ai(OFFICE)), (2.0, Set(P::WealthFund, 0.02))]),
    story(ANSWER, Base::America, "Tax on automation", "Office AI, and tasks done by AI are taxed at 50%.", &[(0.0, Ai(OFFICE)), (2.0, Set(P::AutomationTax, 0.5))]),
    story(ANSWER, Base::America, "Four-day week", "Office AI, and a 32-hour week.", &[(0.0, Ai(OFFICE)), (8.0, Set(P::WorkWeek, 32.0))]),
    story(ANSWER, Base::America, "Retraining for all", "Office AI, and 1.5% of GDP for retraining.", &[(0.0, Ai(OFFICE)), (0.0, Set(P::Retraining, 0.015))]),
    story(ANSWER, Base::America, "Half of offices off limits", "Office AI, but the law caps it at half of all tasks.", &[(0.0, Ai(OFFICE)), (2.0, Set(P::AiOfficeCap, 0.5))]),
    story(ANSWER, Base::America, "State-owned AI", "Office AI, and the state takes its profits.", &[(0.0, Ai(OFFICE)), (5.0, Set(P::NationalizeAi, 1.0))]),
    story(ANSWER, Base::America, "All work replaced, basic income", "Fast AI and robots, with a basic income of 35%.", &[(0.0, Ai(ALL_JOBS)), (5.0, Set(P::Ubi, 0.35))]),
    story(ANSWER, Base::America, "All work replaced, wealth fund", "Fast AI and robots, with 4% of all shares to the public each year.", &[(0.0, Ai(ALL_JOBS)), (2.0, Set(P::WealthFund, 0.04))]),

    story(ANSWER, Base::America, "Wealth fund, no money in politics", "Office AI, the 2% fund, and strict limits on campaign money.", &[(0.0, Ai(OFFICE)), (0.0, Set(P::CampaignLimits, 1.0)), (2.0, Set(P::WealthFund, 0.02))]),
    story(ANSWER, Base::America, "Strong unions", "Office AI, and unions as strong as in Sweden. They strike when machines take jobs.", &[(0.0, Ai(OFFICE)), (0.0, Set(P::Unions, 0.7))]),

    story(WAR, Base::Modern, "World war", "Two blocs of all nations fight.", &[(0.0, Do(H::WorldWar))]),
    story(WAR, Base::Industrial, "World war of the steam age", "Two blocs of all nations fight.", &[(0.0, Do(H::WorldWar))]),
    story(WAR, Base::Modern, "Two blocs", "Alliances split the world, and nobody shoots yet.", &[(0.0, Do(H::Blocs))]),
    story(WAR, Base::Modern, "Murder that starts a war", "Blocs form, then a leader is killed and a rival is attacked.", &[(0.0, Do(H::Blocs)), (2.0, Do(H::Assassination)), (2.1, Do(H::War))]),
    story(WAR, Base::Modern, "Arms race", "Every nation spends 12% of its income on arms.", &[(0.0, All(P::Military, 0.12))]),
    story(WAR, Base::Modern, "Three cities lost", "Nuclear weapons hit the first nation.", &[(0.0, Do(H::NuclearStrike))]),
    story(WAR, Base::Modern, "Nuclear world war", "Every nation is hit, and soot dims the sun.", &[(0.0, Do(H::WorldWar)), (1.0, Every(H::NuclearStrike))]),
    story(WAR, Base::Industrial, "Eternal peace", "No wars from now on.", &[(0.0, Chaos(PEACEFUL))]),
    story(WAR, Base::Industrial, "Peace league", "Nations found a league, 60 years early.", &[(0.0, Do(H::League))]),
    story(WAR, Base::Industrial, "Warlike world", "Disputes turn into war three times as often.", &[(0.0, Chaos(Chaos { war: 3.0, ..Chaos::all(1.0) }))]),
    story(WAR, Base::Industrial, "The first nation attacks everyone", "Full aggression, no allies, 15% of income for arms.", &[(0.0, Set(P::Aggression, 1.0)), (0.0, Set(P::Alliances, 0.0)), (0.0, Set(P::Military, 0.15))]),
    story(WAR, Base::Industrial, "The first nation stays out", "It never attacks and joins no alliance.", &[(0.0, Set(P::Aggression, 0.0)), (0.0, Set(P::Alliances, 0.0))]),

    story(FAITH, Base::Industrial, "Holy war", "A war over faith.", &[(0.0, Do(H::HolyWar))]),
    story(FAITH, Base::Industrial, "Schism", "The largest faith splits in two.", &[(0.0, Do(H::Schism))]),
    story(FAITH, Base::Ancient, "Age of zeal", "Faith matters three times as much.", &[(0.0, Chaos(Chaos { faith: 3.0, ..Chaos::all(1.0) }))]),
    story(FAITH, Base::Industrial, "One state church", "Every nation backs its main faith and forbids the others.", &[(0.0, All(P::StateFaith, 1.0)), (0.0, All(P::FaithFreedom, 0.0))]),
    story(FAITH, Base::Industrial, "Free faith everywhere", "No state church and full freedom.", &[(0.0, All(P::StateFaith, 0.0)), (0.0, All(P::FaithFreedom, 1.0))]),
    story(FAITH, Base::Modern, "Loss of faith", "Most people stop believing within a few years.", &[(0.0, Do(H::Secularization))]),

    story(EMPIRE, Base::Industrial, "Scramble for colonies", "The first nation takes four regions overseas.", &[(0.0, Do(H::Scramble))]),
    story(EMPIRE, Base::Industrial, "Colonies squeezed", "The same, and it takes all it can from them.", &[(0.0, Do(H::Scramble)), (0.0, Set(P::ColonyRule, 1.0))]),
    story(EMPIRE, Base::Industrial, "Colonies as equals", "The same, but they keep their income and get the same schools.", &[(0.0, Do(H::Scramble)), (0.0, Set(P::ColonyRule, 0.0))]),
    story(EMPIRE, Base::Industrial, "The first nation builds an empire", "It attacks without scruple, arms, and squeezes what it wins.", &[(0.0, Set(P::Aggression, 1.0)), (0.0, Set(P::Military, 0.12)), (0.0, Set(P::ColonyRule, 1.0))]),
    story(EMPIRE, Base::Industrial, "Slavery kept by law", "No nation abolishes it.", &[(0.0, All(P::Slavery, 0.8))]),
    story(EMPIRE, Base::Ancient, "Slavery everywhere", "Every nation enslaves the people it conquers.", &[(0.0, All(P::Slavery, 1.0))]),
    story(EMPIRE, Base::Ancient, "Slavery never", "No nation allows it.", &[(0.0, All(P::Slavery, 0.0))]),

    story(REVOLT, Base::Industrial, "Workers' uprising", "Factory regions of the first nation rise.", &[(0.0, Do(H::Workers))]),
    story(REVOLT, Base::Industrial, "Year of revolutions", "Workers rise in every nation at once, as in 1848.", &[(0.0, Every(H::Workers))]),
    story(REVOLT, Base::Industrial, "Separatists", "Regions of the first nation fight to leave.", &[(0.0, Do(H::Separatists))]),
    story(REVOLT, Base::Ancient, "Peasants' war", "Peasants rise in every nation.", &[(0.0, Every(H::Peasants))]),
    story(REVOLT, Base::Modern, "Coup", "The army takes over the first nation.", &[(0.0, Do(H::Coup))]),
    story(REVOLT, Base::Modern, "Ten years of coups", "Every nation has a coup in the first year and in the tenth.", &[(0.0, Every(H::Coup)), (10.0, Every(H::Coup))]),
    story(REVOLT, Base::Industrial, "Rebellious people", "Anger turns into revolt three times as often.", &[(0.0, Chaos(Chaos { revolt: 3.0, ..Chaos::all(1.0) }))]),
    story(REVOLT, Base::Industrial, "Ruler's folly", "A pet project fails in every nation, twice.", &[(0.0, Every(H::Blunder)), (4.0, Every(H::Blunder))]),

    story(NATURE, Base::Ancient, "Great volcano", "Three large eruptions in ten years, as around 540.", &[(0.0, Do(H::Volcano)), (4.0, Do(H::Volcano)), (9.0, Do(H::Volcano))]),
    story(NATURE, Base::Modern, "Volcano in a modern world", "One very large eruption.", &[(0.0, Do(H::Volcano)), (0.1, Do(H::Volcano))]),
    story(NATURE, Base::Ancient, "Little ice age", "Colder by about a degree, for more than a century.", &[(0.0, Do(H::LittleIceAge))]),
    story(NATURE, Base::Ancient, "Great plague", "A new plague that few have met.", &[(0.0, Do(H::GreatPlague))]),
    story(NATURE, Base::Modern, "Pandemic", "A new disease goes around the world.", &[(0.0, Do(H::Pandemic))]),
    story(NATURE, Base::Modern, "Solar storm", "Grids fail across the world.", &[(0.0, Do(H::SolarStorm))]),
    story(NATURE, Base::Industrial, "Potato blight", "Pests and drought ruin three harvests of the first nation.", &[(0.0, Do(H::Locusts)), (0.0, Do(H::Drought)), (1.0, Do(H::Locusts)), (2.0, Do(H::Locusts))]),
    story(NATURE, Base::Modern, "Wild century", "Three times as many disasters.", &[(0.0, Chaos(Chaos { nature: 3.0, ..Chaos::all(1.0) }))]),
    story(NATURE, Base::Ai, "Heavy climate damage", "Damage at the high end of new studies.", &[(0.0, Future(0, 0.025))]),

    story(CROWD, Base::Modern, "Investment craze", "Everybody buys the same thing until it crashes.", &[(0.0, Do(H::Craze))]),
    story(CROWD, Base::Modern, "World crash", "Markets crash in every nation in the same month.", &[(0.0, Every(H::Crash))]),
    story(CROWD, Base::Modern, "Cool heads", "No crazes, panics, rumors or blunders.", &[(0.0, Chaos(Chaos { irrational: 0.0, ..Chaos::all(1.0) }))]),
    story(CROWD, Base::Modern, "Hot heads", "Three times as many crazes, panics, rumors and blunders.", &[(0.0, Chaos(Chaos { irrational: 3.0, ..Chaos::all(1.0) }))]),
    story(CROWD, Base::Modern, "Trade stops", "Every nation closes its borders to goods.", &[(0.0, All(P::Openness, 0.0))]),
    story(CROWD, Base::Modern, "Energy crisis", "Energy costs twice as much for two years.", &[(0.0, Shock(ShockKind::Energy, 1.0, 2.0))]),
    story(CROWD, Base::Modern, "Debt binge", "Every nation runs deficits of 10% of income.", &[(0.0, All(P::Deficit, 0.10))]),

    story(MIX, Base::Modern, "Perfect storm", "A pandemic, a crash, a drought and a war within three years.", &[(0.0, Do(H::Pandemic)), (0.5, Every(H::Crash)), (1.5, Do(H::Drought)), (2.5, Do(H::War))]),
    story(MIX, Base::Modern, "World without chance", "No wars, revolts, crazes or disasters.", &[(0.0, Chaos(Chaos::all(0.0)))]),
    story(MIX, Base::Modern, "World of chaos", "Everything goes wrong three times as often.", &[(0.0, Chaos(Chaos::all(3.0)))]),
    story(MIX, Base::Ai, "Office AI in every nation", "The whole world automates offices.", &[(0.0, Ai(OFFICE))]),
    story(MIX, Base::Ai, "All work replaced, world of rivals", "Fast AI and robots while two blocs arm.", &[(0.0, Ai(ALL_JOBS)), (0.0, Do(H::Blocs)), (0.0, All(P::Military, 0.10))]),
    story(MIX, Base::Ai, "Office AI and world war", "War breaks out while offices empty.", &[(0.0, Ai(OFFICE)), (8.0, Do(H::WorldWar))]),
];

impl Move {
    /// The choices this amounts to in a given world.
    pub fn choices(self, w: &World) -> Vec<Choice> {
        let all = || {
            w.nations
                .iter()
                .filter(|n| n.alive)
                .map(|n| n.id)
                .collect::<Vec<u8>>()
        };
        let policy = |nation: u8, policy: P, v: f64| Choice::Policy {
            nation,
            policy,
            value: Some(v),
        };
        match self {
            Set(p, v) => vec![policy(0, p, v)],
            All(p, v) => all().into_iter().map(|n| policy(n, p, v)).collect(),
            Do(what) => {
                let size = |n: &&Nation| n.flows.gdp * n.exchange;
                let alive = || w.nations.iter().filter(|n| n.alive);
                let largest = alive().max_by(|a, b| size(a).total_cmp(&size(b)));
                let first = alive().find(|n| n.id == 0).or(largest);
                first
                    .map(|n| Choice::Event { nation: n.id, what })
                    .into_iter()
                    .collect()
            }
            Every(what) => all()
                .into_iter()
                .map(|nation| Choice::Event { nation, what })
                .collect(),
            Shock(kind, size, years) => vec![Choice::Shock {
                nation: 0,
                shock: crate::types::Shock {
                    kind,
                    size,
                    years,
                    age: 0.0,
                },
            }],
            Ai(p) => vec![Choice::Ai(p)],
            Future(field, v) => {
                let mut f: FutureParams = w.future;
                f.set(field, v);
                vec![Choice::Future(f)]
            }
            Chaos(c) => vec![Choice::Chaos(c)],
        }
    }
}

fn play(base: Base, moves: &[(f64, Move)], w: &mut World, done: &mut usize) {
    while let Some((after, m)) = moves.get(*done) {
        if w.year < base.split() + after - 1e-6 {
            break;
        }
        for c in m.choices(w) {
            c.apply(w);
        }
        *done += 1;
    }
}

/// What a story of your own does to many worlds.
pub struct Outcome {
    /// Years after the split.
    pub years: Vec<f64>,
    /// For each statistic asked for: the change against the usual course in each of those years,
    /// as the low tenth, the median and the high tenth of all worlds.
    pub changes: Vec<Vec<[f64; 3]>>,
    pub worlds: usize,
}

/// How a statistic is compared: amounts as a ratio, shares and rates as a difference.
pub fn as_ratio(s: S) -> bool {
    !matches!(s.fmt(), Fmt::Percent)
}

/// Plays `moves` in `worlds` worlds next to the same worlds without them. Reads the first nation of
/// America, and the whole world elsewhere. `done` counts finished worlds. Setting `stop` ends it
/// early, with the worlds finished by then.
pub fn try_out(
    base: Base,
    moves: &[(f64, Move)],
    stats: &[S],
    worlds: u32,
    done: &AtomicUsize,
    stop: &AtomicBool,
) -> Outcome {
    const POINTS: usize = 30;
    let mut moves = moves.to_vec();
    moves.sort_by(|a, b| a.0.total_cmp(&b.0));
    let last = base.horizons()[1];
    let years: Vec<f64> = (1..=POINTS)
        .map(|i| last * i as f64 / POINTS as f64)
        .collect();
    let follow = |mut w: World, moves: &[(f64, Move)]| -> Vec<Vec<f64>> {
        let mut made = 0;
        let mut out = Vec::new();
        for y in &years {
            while w.year < base.split() + y - 1e-6 && !stop.load(Ordering::Relaxed) {
                play(base, moves, &mut w, &mut made);
                w.step();
                w.events.clear();
            }
            let all = match base {
                Base::America => w.nations[0].stats.clone(),
                _ => world(&w.nations),
            };
            out.push(stats.iter().map(|s| all[*s as usize] as f64).collect());
        }
        out
    };
    let runs: Vec<Vec<Vec<f64>>> = (1..worlds + 1)
        .into_par_iter()
        .with_max_len(1)
        .filter_map(|seed| {
            let mut w = World::new(&base.config(seed as u64));
            while w.year < base.split() - 1e-6 && !stop.load(Ordering::Relaxed) {
                w.step();
                w.events.clear();
            }
            let usual = follow(w.clone(), &[]);
            let mut new = follow(w, &moves);
            if stop.load(Ordering::Relaxed) {
                return None;
            }
            for (a, b) in new.iter_mut().zip(&usual) {
                for ((a, b), s) in a.iter_mut().zip(b).zip(stats) {
                    let scale = if as_ratio(*s) { b.abs().max(1e-9) } else { 1.0 };
                    *a = (*a - b) / scale;
                }
            }
            done.fetch_add(1, Ordering::Relaxed);
            Some(new)
        })
        .collect();
    let changes = (0..stats.len())
        .map(|k| {
            (0..years.len())
                .map(|y| {
                    let mut v: Vec<f64> = runs.iter().map(|r| r[y][k]).collect();
                    v.sort_by(f64::total_cmp);
                    [0.1, 0.5, 0.9].map(|q| {
                        let at = q * v.len().saturating_sub(1) as f64;
                        match (v.get(at.floor() as usize), v.get(at.ceil() as usize)) {
                            (Some(a), Some(b)) => a + (b - a) * at.fract(),
                            _ => f64::NAN,
                        }
                    })
                })
                .collect()
        })
        .collect();
    Outcome {
        years,
        changes,
        worlds: runs.len(),
    }
}

impl Scenario {
    /// Applies what is due at `year` to a world. `done` counts the moves already made.
    pub fn play(&self, w: &mut World, done: &mut usize) {
        play(self.base, self.moves, w, done);
    }

    /// Adds a branch where this happens to a timeline of the right kind, and runs it to `until`.
    pub fn run(&self, t: &mut Timeline, until: f64) {
        t.switch(0);
        while t.world.year < self.base.split() - 1e-6 {
            t.advance();
        }
        t.seek(t.step_at_year(self.base.split()));
        t.fork(self.name.into());
        let mut done = 0;
        loop {
            while let Some((after, m)) = self.moves.get(done) {
                if t.world.year < self.base.split() + after - 1e-6 {
                    break;
                }
                for c in m.choices(&t.world) {
                    t.decide(c);
                }
                done += 1;
            }
            if t.world.year >= until - 1e-6 {
                break;
            }
            t.advance();
        }
    }
}
