//! Moves every rule in the table to its lowest and highest setting and prints what changes:
//! `levers [seeds] [year]`. Rows show the difference from current law, averaged over seeds.

use econ_sim::experiments::{apply, REFORM_YEAR};
use econ_sim::history::History;
use econ_sim::policy::{P, POLICIES};
use econ_sim::rules::RULES;
use econ_sim::stats::{NS, S};
use econ_sim::{Config, Timeline};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

const SHOWN: [(S, &str, f64); 9] = [
    (S::GdpPerHead, "gdp%", 0.0),
    (S::RealWage, "wage%", 0.0),
    (S::Unemployment, "jobless", 100.0),
    (S::Inflation, "infl", 100.0),
    (S::DebtRatio, "debt", 100.0),
    (S::TaxShare, "tax", 100.0),
    (S::Rent, "rent%", 0.0),
    (S::AiOffice, "ai", 100.0),
    (S::RuleLives, "lives", 1.0),
];

/// Mean of each statistic over the last five years.
fn run(seed: u64, set: Option<(P, f64)>, until: f64) -> [f64; NS] {
    let mut cfg = Config::replay(History::Today);
    (cfg.seed, cfg.future.risk) = (seed, 0.0);
    let mut t = Timeline::new(cfg);
    let (mut sum, mut n, mut done) = ([0.0; NS], 0.0, false);
    while t.world.year < until - 1e-6 {
        if !done && t.world.year >= REFORM_YEAR - 1e-6 {
            done = true;
            if let Some(x) = set {
                apply(&mut t, 0, &[x]);
            }
        }
        t.advance();
        if t.world.year > until - 5.0 {
            for (x, v) in sum.iter_mut().zip(&t.world.nations[0].stats) {
                *x += *v as f64;
            }
            n += 1.0;
        }
    }
    let error = t.world.money_error();
    assert!(error < 1e-6, "money is off by {error} with {set:?}");
    sum.map(|x| x / n)
}

fn main() {
    let mut args = std::env::args().skip(1);
    let seeds: u64 = args.next().and_then(|x| x.parse().ok()).unwrap_or(2);
    let until: f64 = args.next().and_then(|x| x.parse().ok()).unwrap_or(2045.0);
    let mut jobs = vec![None];
    for r in RULES {
        let d = &POLICIES[r.p as usize];
        for v in [d.min, d.max] {
            if (v - r.now).abs() > 1e-12 {
                jobs.push(Some((r.p, v)));
            }
        }
    }
    let next = AtomicUsize::new(0);
    let out = Mutex::new(vec![[0.0; NS]; jobs.len()]);
    std::thread::scope(|sc| {
        for _ in 0..6 {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= jobs.len() * seeds as usize {
                    break;
                }
                let k = i / seeds as usize;
                let x = run(1 + i as u64 % seeds, jobs[k], until);
                for (a, b) in out.lock().unwrap()[k].iter_mut().zip(x) {
                    *a += b / seeds as f64;
                }
            });
        }
    });
    let out = out.into_inner().unwrap();
    print!("{:36} {:>8}", "rule", "level");
    for (_, name, _) in SHOWN {
        print!(" {name:>8}");
    }
    println!();
    for (job, row) in jobs.iter().zip(&out).skip(1) {
        let Some((p, v)) = job else { continue };
        print!("{:36} {v:8.4}", POLICIES[*p as usize].name);
        for (s, _, k) in SHOWN {
            let (a, b) = (out[0][s as usize], row[s as usize]);
            let x = if k > 0.0 {
                (b - a) * k
            } else {
                (b / a - 1.0) * 100.0
            };
            print!(" {x:8.2}");
        }
        println!();
    }
}
