//! Varies every guess of the model at once and counts how often each conclusion survives:
//! `sensitivity [settings] [seeds] [out.csv] [america|worlds|steam|money]`.
//!
//! Every guess is multiplied by its own random number between 1/1.5 and 1.5. Each setting plays a
//! story and the story it is compared with in the same worlds.

use econ_sim::guess::{Guesses, G};
use econ_sim::policy::P;
use econ_sim::scenarios::{Base, Scenario, SCENARIOS};
use econ_sim::stats::{world, S};
use econ_sim::tech::{has, T};
use econ_sim::turmoil::Chaos;
use econ_sim::{Config, World};
use rayon::prelude::*;

const MOST: f64 = 1.5;

/// A conclusion of the documents: story, what it is compared with, statistic, and the sign claimed.
struct Claim {
    text: &'static str,
    part: &'static str,
    story: &'static str,
    against: &'static str,
    stat: S,
    ratio: bool,
    sign: f64,
}

const fn claim(
    part: &'static str,
    text: &'static str,
    story: &'static str,
    against: &'static str,
    (stat, ratio): (S, bool),
    sign: f64,
) -> Claim {
    Claim {
        text,
        part,
        story,
        against,
        stat,
        ratio,
        sign,
    }
}

const USUAL: &str = "";
const OFFICE: &str = "Office work replaced";
const BOTH: &str = "Office and physical work";
#[rustfmt::skip]
const CLAIMS: &[Claim] = &[
    claim("america", "Office AI raises income", OFFICE, "No more AI progress", (S::GdpPerHead, true), 1.0),
    claim("america", "Office AI lowers office pay", OFFICE, "No more AI progress", (S::OfficeWage, true), -1.0),
    claim("america", "Office AI lowers labor's share of income", OFFICE, "No more AI progress", (S::LaborShare, false), -1.0),
    claim("america", "Office AI widens the income gap", OFFICE, "No more AI progress", (S::Gini, false), 1.0),
    claim("america", "Robots push manual pay below office AI alone", BOTH, OFFICE, (S::LaborerWage, true), -1.0),
    claim("america", "A basic income lifts the poorest", "Basic income", OFFICE, (S::LivingBottom, true), 1.0),
    claim("america", "A wealth fund narrows the income gap", "Public wealth fund", OFFICE, (S::Gini, false), -1.0),
    claim("america", "Limits on campaign money make the fund work better", "Wealth fund, no money in politics", "Public wealth fund", (S::Gini, false), -1.0),
    claim("worlds", "A world war leaves people poorer 25 years on", "World war", USUAL, (S::GdpPerHead, true), -1.0),
    claim("worlds", "Closing all borders leaves people poorer", "Trade stops", USUAL, (S::GdpPerHead, true), -1.0),
    claim("worlds", "An arms race leaves people poorer", "Arms race", USUAL, (S::GdpPerHead, true), -1.0),
    claim("worlds", "Ten years of coups leave people poorer", "Ten years of coups", USUAL, (S::GdpPerHead, true), -1.0),
    claim("worlds", "Colonies ruled as equals learn to read sooner", "Colonies as equals", "Colonies squeezed", (S::Literacy, false), 1.0),
];

struct Rng(u64);
impl Rng {
    fn f(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// Setting 0 is the usual one.
fn setting(k: usize) -> Guesses {
    let mut g = Guesses::default();
    let mut rng = Rng(k as u64 * 7919);
    for id in G::ALL.iter().filter(|_| k > 0) {
        g.set(*id, MOST.powf(2.0 * rng.f() - 1.0));
    }
    g
}

fn start(base: Base, seed: u64, g: Guesses) -> World {
    let mut w = World::new(&Config {
        guess: g,
        ..base.config(seed)
    });
    while w.year < base.split() - 1e-6 {
        w.step();
        w.events.clear();
    }
    w
}

/// The last two years of a story, or of the usual course.
fn end_of(start: &World, base: Base, story: Option<&Scenario>) -> Vec<f64> {
    let mut w = start.clone();
    let end = base.split() + base.horizons()[1];
    let (mut done, mut n) = (0, 0.0);
    let mut sum = vec![0.0; start.nations[0].stats.len()];
    while w.year < end - 1e-6 {
        if let Some(s) = story {
            s.play(&mut w, &mut done);
        }
        w.step();
        w.events.clear();
        if w.year > end - 2.0 {
            let all = match base {
                Base::America => w.nations[0].stats.clone(),
                _ => world(&w.nations),
            };
            sum.iter_mut().zip(all).for_each(|(a, b)| *a += b as f64);
            n += 1.0;
        }
    }
    sum.iter().map(|x| x / n).collect()
}

fn find(name: &str) -> Option<&'static Scenario> {
    (!name.is_empty()).then(|| {
        let mut all = SCENARIOS.iter();
        all.find(|s| s.name == name).expect("story exists")
    })
}

fn median(v: &mut [f64]) -> f64 {
    v.sort_by(f64::total_cmp);
    let n = v.len();
    (v[(n - 1) / 2] + v[n / 2]) / 2.0
}

/// Year of the first steam engine, or 2100 if nobody finds it by then.
fn steam(seed: u64, g: Guesses, war: f64) -> f64 {
    let mut w = World::new(&Config {
        seed,
        guess: g,
        width: 70,
        height: 40,
        nations: 8,
        max_firms: 2000,
        chaos: Chaos {
            war,
            ..Chaos::all(1.0)
        },
        ..Config::default()
    });
    while w.year < 2100.0 && !w.nations.iter().any(|n| n.alive && has(n.tech, T::Steam)) {
        w.step();
        w.events.clear();
    }
    w.year
}

/// Extra output per borrowed unit over three years in a modern world.
fn borrowed(seed: u64, g: Guesses) -> f64 {
    let run = |extra: f64| {
        let mut w = start(Base::Modern, seed, g);
        let end = w.year + 3.0;
        let now = w.nations[0].p(P::Deficit);
        w.nations[0].overrides[P::Deficit as usize] = Some(now + extra);
        let (mut made, mut owed) = (0.0, 0.0);
        while w.year < end {
            let dt = w.step();
            w.events.clear();
            let n = &w.nations[0];
            made += n.stats[S::GdpPerHead as usize] as f64 * dt;
            owed = n.stats[S::DebtRatio as usize] as f64;
        }
        (made, owed)
    };
    let (a, b) = (run(0.0), run(0.03));
    let per_year = a.0 / 3.0;
    ((b.0 - a.0) / per_year) / (b.1 - a.1).max(0.01)
}

struct Result {
    text: String,
    sign: f64,
    ratio: bool,
    effects: Vec<f64>,
}

fn main() -> std::io::Result<()> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let number = |k: usize, usual: u32| a.get(k).and_then(|x| x.parse().ok()).unwrap_or(usual);
    let (settings, seeds) = (number(0, 64), number(1, 3));
    let part = a.get(3).cloned().unwrap_or_default();
    let jobs: Vec<(usize, u64)> = (0..=settings as usize)
        .flat_map(|k| (1..=seeds as u64).map(move |s| (k, s)))
        .collect();
    let mut results = Vec::new();
    let group = |all: Vec<f64>| -> Vec<f64> {
        all.chunks(seeds as usize)
            .map(|c| median(&mut c.to_vec()))
            .collect()
    };
    let picked: Vec<&Claim> = CLAIMS
        .iter()
        .filter(|c| part.is_empty() || c.part == part)
        .collect();
    let runs: Vec<Vec<f64>> = jobs
        .par_iter()
        .with_max_len(1)
        .map(|&(k, seed)| {
            let g = setting(k);
            let mut starts: Vec<(Base, World)> = Vec::new();
            let mut ends: Vec<(Base, &str, Vec<f64>)> = Vec::new();
            let mut out = Vec::new();
            for c in &picked {
                let base = find(c.story).unwrap().base;
                if !starts.iter().any(|s| s.0 == base) {
                    starts.push((base, start(base, seed, g)));
                }
                let w = &starts.iter().find(|s| s.0 == base).unwrap().1;
                for name in [c.story, c.against] {
                    if !ends.iter().any(|e| e.0 == base && e.1 == name) {
                        ends.push((base, name, end_of(w, base, find(name))));
                    }
                }
                let read = |name: &str| {
                    let e = ends.iter().find(|e| e.0 == base && e.1 == name).unwrap();
                    e.2[c.stat as usize]
                };
                let (x, y) = (read(c.story), read(c.against));
                out.push(if c.ratio { x / y - 1.0 } else { x - y });
            }
            out
        })
        .collect();
    for (i, c) in picked.iter().enumerate() {
        results.push(Result {
            text: c.text.into(),
            sign: c.sign,
            ratio: c.ratio,
            effects: group(runs.iter().map(|r| r[i]).collect()),
        });
    }
    if part.is_empty() || part == "steam" {
        let v = jobs.par_iter().with_max_len(1);
        let v = v.map(|&(k, s)| (steam(s, setting(k), 0.0) - steam(s, setting(k), 1.0)) / 100.0);
        results.push(Result {
            text: "Peace brings the steam engine sooner (in centuries)".into(),
            sign: -1.0,
            ratio: false,
            effects: group(v.collect()),
        });
    }
    if part.is_empty() || part == "money" {
        let v = jobs.par_iter().with_max_len(1);
        results.push(Result {
            text: "Public borrowing raises output in the same three years".into(),
            sign: 1.0,
            ratio: false,
            effects: group(v.map(|&(k, s)| borrowed(s, setting(k))).collect()),
        });
    }

    println!("| Conclusion | Usual | Holds in | Middle | Range of 90% | Depends most on |");
    println!("|---|---:|---:|---:|---|---|");
    let mut csv = String::from("conclusion,setting,effect\n");
    for r in &results {
        let v = &r.effects[1..];
        for (k, x) in r.effects.iter().enumerate() {
            csv += &format!("{},{k},{x:.5}\n", r.text.replace(',', ""));
        }
        let holds = v.iter().filter(|x| **x * r.sign > 0.0).count();
        let mut s = v.to_vec();
        s.sort_by(f64::total_cmp);
        let at = |q: f64| s[(q * (s.len() - 1) as f64).round() as usize];
        let mut links: Vec<(f64, &str)> = G::ALL
            .iter()
            .map(|g| {
                let x: Vec<f64> = (1..r.effects.len())
                    .map(|k| setting(k).times(*g).ln())
                    .collect();
                (rank_link(&x, v), g.name())
            })
            .collect();
        links.sort_by(|a, b| b.0.abs().total_cmp(&a.0.abs()));
        // About what chance gives the strongest of so many guesses once in twenty tries.
        let chance = 3.1 / (v.len() as f64).sqrt();
        let most: Vec<String> = links
            .iter()
            .take(2)
            .filter(|l| l.0.abs() > chance)
            .map(|l| format!("{} ({:+.2})", l.1, l.0))
            .collect();
        let show = |x: f64| {
            if r.text.contains("centuries") || r.text.contains("borrowing") {
                format!("{x:+.2}")
            } else if r.ratio {
                format!("{:+.1}%", 100.0 * x)
            } else {
                format!("{:+.1} pts", 100.0 * x)
            }
        };
        println!(
            "| {} | {} | {:.0}% | {} | {} to {} | {} |",
            r.text,
            show(r.effects[0]),
            100.0 * holds as f64 / v.len() as f64,
            show(median(&mut v.to_vec())),
            show(at(0.05)),
            show(at(0.95)),
            if most.is_empty() {
                "nothing in particular".into()
            } else {
                most.join(", ")
            }
        );
    }
    if let Some(path) = a.get(2).filter(|p| *p != "-") {
        std::fs::write(path, csv)?;
    }
    Ok(())
}

/// Correlation of ranks.
fn rank_link(x: &[f64], y: &[f64]) -> f64 {
    let ranks = |v: &[f64]| -> Vec<f64> {
        v.iter()
            .map(|a| v.iter().filter(|b| *b < a).count() as f64)
            .collect()
    };
    let (x, y) = (ranks(x), ranks(y));
    let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
    let (mx, my) = (mean(&x), mean(&y));
    let mut s = [0.0; 3];
    for (a, b) in x.iter().zip(&y) {
        s[0] += (a - mx) * (b - my);
        s[1] += (a - mx).powi(2);
        s[2] += (b - my).powi(2);
    }
    s[0] / (s[1] * s[2]).sqrt().max(1e-12)
}
