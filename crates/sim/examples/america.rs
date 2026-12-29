//! Projects America from 2025 to 2060 many times and writes yearly CSV files:
//! `america DIR [seeds] [futures] [file]`. With a file name only that file is written.
//!
//! `runs.csv` holds the baseline, every reform and the AI scenarios with the same seeds.
//! `areas.csv` holds the groups of states. `futures.csv` draws uncertain assumptions at random, and
//! `swing.csv` moves one assumption at a time. `nuclear.csv` crosses reactor cost with licensing and
//! `cross.csv` crosses AI scenarios with what the government does about them. `reforms.csv` lists the
//! reforms and who decides on them.

use econ_sim::experiments::{apply, Reform, REFORMS, REFORM_YEAR};
use econ_sim::future::FutureParams;
use econ_sim::history::History;
use econ_sim::local::{Local, NA};
use econ_sim::policy::P;
use econ_sim::rng::Rng;
use econ_sim::stats::{ALL, S};
use econ_sim::{AiParams, Config, Timeline};
use std::fmt::Write as _;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

const END: f64 = 2060.0;

struct Job {
    case: String,
    seed: u64,
    ai: AiParams,
    future: FutureParams,
    reform: Option<&'static Reform>,
    migrants: Option<f64>,
    /// Policies fixed from the reform year on.
    set: &'static [(P, f64)],
}

impl Job {
    fn new(case: &str, seed: u64) -> Self {
        Self {
            case: case.into(),
            seed,
            ai: AiParams::default(),
            future: FutureParams::default(),
            reform: None,
            migrants: None,
            set: &[],
        }
    }
}

/// Yearly rows of a run, and rows for the groups of states every fifth year.
fn run(j: &Job) -> (String, String) {
    let mut cfg = Config::replay(History::Today);
    (cfg.seed, cfg.ai, cfg.future) = (j.seed, j.ai, j.future);
    let mut t = Timeline::new(cfg);
    let (mut rows, mut areas) = (String::new(), String::new());
    let mut enacted = false;
    let mut sums = [0.0f64; ALL.len()];
    let mut count = 0.0;
    let mut next = 2026.0;
    if let Some(l) = &t.world.nations[0].local {
        states(&mut areas, j, 2025, l);
    }
    while t.world.year < END - 1e-6 {
        if !enacted && t.world.year >= REFORM_YEAR - 1e-6 {
            enacted = true;
            if let Some(r) = j.reform {
                r.enact(&mut t);
            }
            apply(&mut t, 0, j.set);
            if let Some(m) = j.migrants {
                apply(&mut t, 0, &[(P::Migrants, m)]);
            }
        }
        t.advance();
        let n = &t.world.nations[0];
        for (x, v) in sums.iter_mut().zip(&n.stats) {
            *x += *v as f64;
        }
        count += 1.0;
        if t.world.year >= next - 1e-6 {
            // Yearly means, named after the year they cover.
            let year = next as u32 - 1;
            write!(rows, "{},{},{year}", j.case, j.seed).unwrap();
            for x in &sums {
                write!(rows, ",{:.6}", x / count).unwrap();
            }
            rows.push('\n');
            if let (Some(l), 0) = (&n.local, (year + 1) % 5) {
                states(&mut areas, j, year + 1, l);
            }
            (sums, count, next) = ([0.0; ALL.len()], 0.0, next + 1.0);
        }
    }
    (rows, areas)
}

fn states(out: &mut String, j: &Job, year: u32, l: &Local) {
    for a in 0..NA {
        let x = &l.areas[a];
        writeln!(
            out,
            "{},{},{year},{},{:.4},{:.4},{:.4},{:.4},{:.4},{:.5}",
            j.case,
            j.seed,
            Local::name(a),
            x.people,
            x.income,
            x.homes,
            x.rent,
            x.price,
            x.building
        )
        .unwrap();
    }
}

fn pool(jobs: &[Job]) -> (String, String) {
    let next = AtomicUsize::new(0);
    let done = Mutex::new(Vec::new());
    std::thread::scope(|sc| {
        for _ in 0..6 {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(j) = jobs.get(i) else { break };
                let x = run(j);
                done.lock().unwrap().push((i, x));
            });
        }
    });
    let mut v = done.into_inner().unwrap();
    v.sort_by_key(|x| x.0);
    v.into_iter()
        .fold((String::new(), String::new()), |mut all, (_, x)| {
            all.0 += &x.0;
            all.1 += &x.1;
            all
        })
}

/// One assumption at a low and a high value.
type Swing = (&'static str, fn(&mut Job), fn(&mut Job));

#[rustfmt::skip]
const SWINGS: &[Swing] = &[
    ("Productivity trend 0.6% or 1.8%", |j| j.future.progress = 0.006, |j| j.future.progress = 0.018),
    ("AI speed: none or triple", |j| j.ai.mind_speed = 0.0, |j| j.ai.mind_speed = 2.1),
    ("AI ceiling 25% or 95%", |j| j.ai.ceiling = 0.25, |j| j.ai.ceiling = 0.95),
    ("Robot speed: none or five times", |j| j.ai.body_speed = 0.0, |j| j.ai.body_speed = 2.0),
    ("New jobs from AI: few or many", |j| j.ai.new_jobs = 0.2, |j| j.ai.new_jobs = 1.8),
    ("Migration -0.15% or 0.86% a year", |j| j.migrants = Some(-0.0015), |j| j.migrants = Some(0.0086)),
    ("Bad luck: none or double", |j| j.future.risk = 0.0, |j| j.future.risk = 2.0),
    ("Climate damage: none or four times", |j| j.future.damage = 0.0, |j| j.future.damage = 0.014),
    ("Clean energy learning 10% or 30%", |j| j.future.clean_learning = 0.10, |j| j.future.clean_learning = 0.30),
    ("Taiwan war odds 0 or 5% a year", |_| {}, |j| j.future.taiwan = 0.05),
];

/// Answers to AI that a government could try.
const PLANS: [(&str, &[(P, f64)]); 5] = [
    ("Do nothing", &[]),
    ("Basic income", &[(P::Ubi, 0.10)]),
    (
        "Basic income partly paid",
        &[
            (P::Ubi, 0.10),
            (P::WealthTax, 0.02),
            (P::AutomationTax, 0.15),
        ],
    ),
    (
        "Basic income fully paid",
        &[(P::Ubi, 0.10), (P::WealthTax, 0.02), (P::IncomeTax, 0.30)],
    ),
    (
        "Retraining and shorter week",
        &[(P::Retraining, 0.01), (P::WorkWeek, 32.0)],
    ),
];

fn main() -> std::io::Result<()> {
    let mut args = std::env::args().skip(1);
    let dir = args
        .next()
        .expect("usage: america DIR [seeds] [futures] [file]");
    let seeds: u64 = args.next().and_then(|x| x.parse().ok()).unwrap_or(16);
    let futures: u64 = args.next().and_then(|x| x.parse().ok()).unwrap_or(200);
    let only = args.next();
    std::fs::create_dir_all(&dir)?;
    let mut head = String::from("case,seed,year");
    for s in ALL {
        write!(head, ",{s:?}").unwrap();
    }
    head.push('\n');
    // Jobs are only run for the files that were asked for.
    let wanted = |name: &str| only.as_ref().is_none_or(|x| x == name);
    let save = |name: &str, head: &str, body: String| {
        std::fs::write(format!("{dir}/{name}"), format!("{head}{body}"))
    };

    if wanted("reforms.csv") {
        let rows = REFORMS.iter().map(|r| format!("{},{}\n", r.level, r.name));
        save("reforms.csv", "level,name\n", rows.collect())?;
    }

    let mut jobs = Vec::new();
    for seed in 1..=seeds {
        jobs.push(Job::new("Current law", seed));
        for r in REFORMS {
            let mut j = Job::new(r.name, seed);
            j.reform = Some(r);
            jobs.push(j);
        }
        for (name, ai) in AiParams::PRESETS {
            let mut j = Job::new(&format!("AI: {}", name.replace(',', "")), seed);
            j.ai = ai;
            jobs.push(j);
        }
    }
    if wanted("runs.csv") {
        let (rows, areas) = pool(&jobs);
        save("runs.csv", &head, rows)?;
        let area_head = "case,seed,year,area,people,income,homes,rent,price,building\n";
        save("areas.csv", area_head, areas)?;
    }

    let mut jobs = Vec::new();
    for seed in 1..=seeds.div_ceil(2) {
        for (name, low, high) in SWINGS {
            for (side, f) in [("low", low), ("high", high)] {
                let mut j = Job::new(&format!("{name}|{side}"), seed);
                f(&mut j);
                jobs.push(j);
            }
        }
    }
    if wanted("swing.csv") {
        save("swing.csv", &head, pool(&jobs).0)?;
    }

    // AI scenarios against what the government does about them.
    let mut jobs = Vec::new();
    for seed in 1..=seeds.div_ceil(2) {
        for (name, ai) in AiParams::PRESETS {
            for (plan, set) in PLANS {
                let mut j = Job::new(&format!("{}|{plan}", name.replace(',', "")), seed);
                j.ai = ai;
                j.set = set;
                jobs.push(j);
            }
        }
    }
    if wanted("cross.csv") {
        save("cross.csv", &head, pool(&jobs).0)?;
    }

    // Reactor cost against licensing rules.
    let fast = REFORMS.iter().find(|r| r.name == "Fast nuclear licensing");
    let mut jobs = Vec::new();
    for seed in 1..=seeds.min(12) {
        for cost in [2500.0, 4000.0, 5500.0, 7000.0, 10_000.0, 13_000.0] {
            for (rules, reform) in [("today", None), ("fast", fast)] {
                let mut j = Job::new(&format!("{cost}|{rules}"), seed);
                j.future.reactor = cost;
                j.reform = reform;
                jobs.push(j);
            }
        }
    }
    if wanted("nuclear.csv") {
        save("nuclear.csv", &head, pool(&jobs).0)?;
    }

    // Assumptions drawn from the ranges in the research notes.
    let mut dice = Rng::new(2025);
    let mut jobs = Vec::new();
    for k in 0..futures {
        let mut j = Job::new("future", 1000 + k);
        j.future.progress = (0.012 + 0.0035 * dice.normal()).clamp(0.003, 0.025);
        j.future.damage = 0.0035 * (0.7 * dice.normal()).exp();
        j.future.clean_learning = dice.range(0.10, 0.28);
        j.future.taiwan = 0.01;
        j.ai.mind_speed = 0.7 * (0.6 * dice.normal()).exp();
        j.ai.body_speed = 0.4 * (0.6 * dice.normal()).exp();
        j.ai.ceiling = dice.range(0.35, 0.95);
        j.ai.new_jobs = dice.range(0.3, 1.5);
        j.migrants = Some((0.0030 + 0.0025 * dice.normal()).clamp(-0.004, 0.012));
        jobs.push(j);
    }
    if wanted("futures.csv") {
        save("futures.csv", &head, pool(&jobs).0)?;
    }
    println!(
        "{} statistics written to {dir}, first is {}",
        ALL.len(),
        S::Population.name()
    );
    Ok(())
}
