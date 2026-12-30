//! Counts wars, revolts and disasters in invented worlds: `turmoil [worlds] [start]`, where start is
//! `stone`, `industrial` or `modern`. Rates are per nation and century, next to real ones.

use econ_sim::stats::{world, S};
use econ_sim::tech::{has, T};
use econ_sim::turmoil::{Outcome, RevoltKind};
use econ_sim::{Config, Start, WarCause, World};
use rayon::prelude::*;

/// Ages that the counts are split into.
const AGES: [&str; 4] = ["before 1000", "1000 to 1800", "steam age", "nuclear age"];

#[derive(Default, Clone)]
struct Age {
    nation_years: f64,
    years: f64,
    wars: f64,
    many: f64,
    holy: f64,
    worlds: f64,
    strikes: f64,
    dead: f64,
    kinds: [f64; 4],
    ends: [f64; 4],
    revolt_years: f64,
    unrest: f64,
    faithless: f64,
    largest: f64,
    income: f64,
    counts: [f64; 3],
}

fn run(seed: u64, start: Start) -> (Vec<Age>, f64, String) {
    let mut w = World::new(&Config {
        seed,
        start,
        ..Config::default()
    });
    let mut out = vec![Age::default(); AGES.len()];
    let mut seen = (0, 0, [0u32; 3]);
    let mut worst = 0.0f64;
    let mut error = 0.0f64;
    let mut steps = 0;
    let end = match start {
        Start::StoneAge => 1950.0,
        _ => 2060.0,
    };
    while w.year < end {
        let dt = w.step();
        steps += 1;
        let any = |t: T| w.nations.iter().any(|n| n.alive && has(n.tech, t));
        let age = if any(T::Nuclear) {
            3
        } else if any(T::Steam) {
            2
        } else {
            (w.year > 1000.0) as usize
        };
        let a = &mut out[age];
        let alive = w.nations.iter().filter(|n| n.alive).count() as f64;
        a.nation_years += alive * dt;
        a.years += dt;
        let t = &w.turmoil;
        for c in &t.conflicts[seen.0..] {
            a.wars += 1.0;
            a.many += (c.members.count_ones() > 2) as u8 as f64;
            a.holy += (c.cause == WarCause::Faith) as u8 as f64;
        }
        for r in &t.ended[seen.1..] {
            a.kinds[RevoltKind::ALL.iter().position(|k| *k == r.kind).unwrap()] += 1.0;
            a.ends[r.outcome.unwrap_or(Outcome::Settled) as usize] += 1.0;
            a.revolt_years += r.end - r.start;
        }
        let now = [t.crazes, t.coups, t.assassinations];
        for ((x, new), old) in a.counts.iter_mut().zip(now).zip(seen.2) {
            *x += (new - old) as f64;
        }
        seen = (t.conflicts.len(), t.ended.len(), now);
        let all = world(&w.nations);
        a.unrest += all[S::Unrest as usize] as f64 * dt;
        a.income += all[S::GdpPerHead as usize] as f64 * dt;
        let people: f64 = w.regions.iter().map(|r| r.people()).sum();
        let none: f64 = w
            .regions
            .iter()
            .map(|r| r.religion[6] as f64 * r.people())
            .sum();
        let mut sizes = vec![0.0; w.nations.len() + 1];
        for r in &w.regions {
            sizes[(r.owner as usize).min(w.nations.len())] += r.people();
        }
        sizes.pop();
        a.largest += sizes.iter().copied().fold(0.0, f64::max) / people.max(1.0) * dt;
        a.faithless += none / people.max(1.0) * dt;
        worst = worst.max(all[S::Unrest as usize] as f64);
        if steps % 200 == 0 {
            error = error.max(w.money_error());
        }
        for e in w.events.drain(..) {
            if e.text.starts_with("World war") && e.text.contains("begun") {
                out[age].worlds += 1.0;
            }
        }
    }
    for c in &w.turmoil.conflicts {
        out[3].strikes += c.strikes as f64;
        out[3].dead += c.deaths;
    }
    let alive = w.nations.iter().filter(|n| n.alive).count();
    (out, error, format!("{alive}"))
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let count: u32 = a.first().and_then(|x| x.parse().ok()).unwrap_or(16);
    let start = match a.get(1).map(String::as_str) {
        Some("industrial") => Start::Industrial,
        Some("modern") => Start::Modern,
        _ => Start::StoneAge,
    };
    let runs: Vec<_> = (1..count + 1)
        .into_par_iter()
        .with_max_len(1)
        .map(|seed| run(seed as u64, start))
        .collect();
    let error = runs.iter().map(|r| r.1).fold(0.0, f64::max);
    println!(
        "{count} worlds, worst money error {error:.1e}, nations left at the end: {}",
        runs.iter()
            .map(|r| r.2.clone())
            .collect::<Vec<_>>()
            .join(" ")
    );
    for (k, name) in AGES.iter().enumerate() {
        let sum = |f: &dyn Fn(&Age) -> f64| runs.iter().map(|r| f(&r.0[k])).sum::<f64>();
        let (ny, years) = (sum(&|a| a.nation_years), sum(&|a| a.years));
        if years < 1.0 {
            continue;
        }
        let rate = |x: f64| 100.0 * x / ny;
        let wars = sum(&|a| a.wars);
        println!(
            "\n{name}: {years:.0} years, unrest {:.3}, no religion {:.0}%, income {:.0}, nations {:.1}, largest holds {:.0}% of people",
            sum(&|a| a.unrest) / years,
            100.0 * sum(&|a| a.faithless) / years,
            sum(&|a| a.income) / years,
            ny / years,
            100.0 * sum(&|a| a.largest) / years
        );
        println!("  wars per nation and century {:.2}, with more than two nations {:.0}%, over faith {:.0}%, world wars per century {:.2}",
            rate(wars), 100.0 * sum(&|a| a.many) / wars.max(1.0), 100.0 * sum(&|a| a.holy) / wars.max(1.0), 100.0 * sum(&|a| a.worlds) / years);
        let kinds: Vec<String> = RevoltKind::ALL
            .iter()
            .enumerate()
            .map(|(i, k)| format!("{} {:.2}", k.name(), rate(sum(&|a| a.kinds[i]))))
            .collect();
        let total = sum(&|a| a.kinds.iter().sum());
        println!(
            "  revolts {:.2} ({}), mean length {:.1} years",
            rate(total),
            kinds.join(", "),
            sum(&|a| a.revolt_years) / total.max(1.0)
        );
        println!(
            "  ends: crushed {:.0}%, settled {:.0}%, independence {:.0}%, revolution {:.0}%",
            100.0 * sum(&|a| a.ends[0]) / total.max(1.0),
            100.0 * sum(&|a| a.ends[1]) / total.max(1.0),
            100.0 * sum(&|a| a.ends[2]) / total.max(1.0),
            100.0 * sum(&|a| a.ends[3]) / total.max(1.0)
        );
        println!(
            "  crazes {:.2}, coups {:.2}, assassinations {:.2}",
            rate(sum(&|a| a.counts[0])),
            rate(sum(&|a| a.counts[1])),
            rate(sum(&|a| a.counts[2]))
        );
        if k == 3 {
            println!("  nuclear strikes {:.0}", sum(&|a| a.strikes));
        }
    }
}
