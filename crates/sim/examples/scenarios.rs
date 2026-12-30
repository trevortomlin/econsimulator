//! Plays every scenario against the same world without it: `scenarios [seeds] [out.csv] [words]`.
//!
//! Prints markdown tables of medians over seeds. A star marks a change that at least 80% of seeds
//! agree on. With words, only scenarios with that text in their name or group run.

use econ_sim::scenarios::{Base, Scenario, SCENARIOS};
use econ_sim::stats::{world, S};
use econ_sim::World;
use rayon::prelude::*;

/// What is compared. The second value tells whether a change is a ratio.
const SHOWN: [(S, bool, &str); 12] = [
    (S::GdpPerHead, true, "Income"),
    (S::RealWage, true, "Average pay"),
    (S::LaborerWage, true, "Manual pay"),
    (S::OfficeWage, true, "Office pay"),
    (S::LivingBottom, true, "Poorest"),
    (S::Unemployment, false, "Jobless"),
    (S::LaborShare, false, "Labor share"),
    (S::Gini, false, "Gini"),
    (S::Unrest, false, "Unrest"),
    (S::DebtRatio, false, "Debt"),
    (S::Population, true, "People"),
    (S::Literacy, false, "Literacy"),
];
const N: usize = SHOWN.len();

/// Means over the last year (or the last five in ancient times) before each horizon.
type Read = [[Option<[f64; N]>; 2]; 2];

fn play(start: &World, base: Base, story: Option<&Scenario>) -> Read {
    let mut w = start.clone();
    let mut done = 0;
    let mut out = [[None; 2]; 2];
    let window = if base == Base::Ancient { 5.0 } else { 1.0 };
    for (k, h) in base.horizons().into_iter().enumerate() {
        let end = base.split() + h;
        let mut sums = [[0.0; N]; 2];
        let mut count = [0.0; 2];
        while w.year < end - 1e-6 {
            if let Some(s) = story {
                s.play(&mut w, &mut done);
            }
            w.step();
            w.events.clear();
            if w.year < end - window {
                continue;
            }
            let all = world(&w.nations);
            let first = &w.nations[0];
            for (i, (s, ..)) in SHOWN.iter().enumerate() {
                sums[0][i] += all[*s as usize] as f64;
                if first.alive {
                    sums[1][i] += first.stats[*s as usize] as f64;
                }
            }
            count[0] += 1.0;
            count[1] += first.alive as u8 as f64;
        }
        for who in 0..2 {
            if count[who] > 0.0 {
                out[who][k] = Some(sums[who].map(|x| x / count[who]));
            }
        }
    }
    out
}

fn median(v: &mut [f64]) -> f64 {
    v.sort_by(f64::total_cmp);
    let n = v.len();
    if n == 0 {
        return f64::NAN;
    }
    (v[(n - 1) / 2] + v[n / 2]) / 2.0
}

fn main() -> std::io::Result<()> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let seeds: u32 = a.first().and_then(|x| x.parse().ok()).unwrap_or(24);
    let words = a.get(2).cloned().unwrap_or_default().to_lowercase();
    let picked: Vec<&Scenario> = SCENARIOS
        .iter()
        .filter(|s| {
            format!("{} {}", s.group, s.name)
                .to_lowercase()
                .contains(&words)
        })
        .collect();
    let bases: Vec<(Base, u32)> = Base::ALL
        .into_iter()
        .filter(|b| picked.iter().any(|s| s.base == *b))
        .flat_map(|b| (1..=seeds).map(move |k| (b, k)))
        .collect();
    let starts: Vec<(World, Read)> = bases
        .par_iter()
        .with_max_len(1)
        .map(|&(b, seed)| {
            let mut w = World::new(&b.config(seed as u64));
            while w.year < b.split() - 1e-6 {
                w.step();
                w.events.clear();
            }
            let usual = play(&w, b, None);
            (w, usual)
        })
        .collect();
    let jobs: Vec<(usize, usize)> = (0..picked.len())
        .flat_map(|s| {
            let base = picked[s].base;
            let same = |k: &usize| bases[*k].0 == base;
            (0..bases.len())
                .filter(same)
                .map(move |k| (s, k))
                .collect::<Vec<_>>()
        })
        .collect();
    let runs: Vec<Read> = jobs
        .par_iter()
        .with_max_len(1)
        .map(|&(s, k)| play(&starts[k].0, bases[k].0, Some(picked[s])))
        .collect();

    let heads: Vec<&str> = SHOWN.iter().map(|x| x.2).collect();
    let mut csv = format!("group,scenario,world,who,years,seeds,{}\n", heads.join(","));
    let mut group = "";
    for (s, x) in picked.iter().enumerate() {
        if x.group != group {
            group = x.group;
            println!(
                "\n## {group}\n\n| Scenario | World | Who | Years | {} |",
                heads.join(" | ")
            );
            println!("|---|---|---|---:|{}", "---:|".repeat(N));
        }
        for who in 0..2 {
            // America is the only nation of interest in its own world.
            if who == 0 && x.base == Base::America {
                continue;
            }
            for (h, years) in x.base.horizons().into_iter().enumerate() {
                let mut diffs: Vec<Vec<f64>> = vec![Vec::new(); N];
                for (j, r) in jobs.iter().zip(&runs).filter(|(j, _)| j.0 == s) {
                    let (Some(new), Some(old)) = (r[who][h], starts[j.1].1[who][h]) else {
                        continue;
                    };
                    for i in 0..N {
                        diffs[i].push(if SHOWN[i].1 {
                            new[i] / old[i] - 1.0
                        } else {
                            new[i] - old[i]
                        });
                    }
                }
                let count = diffs[0].len();
                let name = ["World", "First nation"][who];
                let mut row = format!(
                    "{},{},{},{name},{years},{count}",
                    x.group,
                    x.name.replace(',', ""),
                    x.base.name()
                );
                let mut line = format!("| {} | {} | {name} | {years} |", x.name, x.base.name());
                for d in &mut diffs {
                    let up = d.iter().filter(|x| **x > 0.0).count() as f64 / count.max(1) as f64;
                    let m = median(d);
                    let sure = if (up >= 0.8 || up <= 0.2) && m.abs() >= 0.0005 {
                        "*"
                    } else {
                        ""
                    };
                    row += &format!(",{m:.5}");
                    line += &format!(" {:+.1}{sure} |", 100.0 * m);
                }
                csv += &row;
                csv.push('\n');
                println!("{line}");
            }
        }
    }
    if let Some(path) = a.get(1).filter(|p| *p != "-") {
        std::fs::write(path, csv)?;
    }
    Ok(())
}
