//! Measures how the model economy answers small policy changes, against published estimates.

use econ_sim::policy::P;
use econ_sim::stats::S;
use econ_sim::{Choice, Config, Shock, ShockKind, Start, Timeline};

/// Name, whether a slump comes first, policy changes and their size in GDP.
type Case = (&'static str, bool, &'static [(P, f64)], f64);

/// Output, unemployment, inflation and interest rate over the three years after a two-year policy
/// change, against the same nation without it.
fn answer(seed: u64, slump: bool, add: &[(P, f64)]) -> [f64; 4] {
    let mut runs = Vec::new();
    for change in [false, true] {
        let mut t = Timeline::new(Config {
            seed,
            start: Start::Modern,
            width: 60,
            height: 36,
            nations: 3,
            max_firms: 3000,
            ..Default::default()
        });
        let go = |t: &mut Timeline, y: f64| {
            while t.world.year < y - 1e-6 {
                t.advance();
            }
        };
        go(&mut t, 1985.0);
        if slump {
            for (kind, size) in [(ShockKind::Confidence, 0.35), (ShockKind::BankLosses, 0.05)] {
                t.decide(Choice::Shock {
                    nation: 0,
                    shock: Shock {
                        kind,
                        size,
                        years: 2.5,
                        age: 0.0,
                    },
                });
            }
            go(&mut t, 1986.0);
        }
        let from = t.world.year;
        // Freeze policy so the government does not answer the change.
        let now = t.world.nations[0].policy.clone();
        for p in [P::Deficit, P::Stimulus] {
            t.decide(Choice::Policy {
                nation: 0,
                policy: p,
                value: Some(now[p as usize]),
            });
        }
        if change {
            for &(p, d) in add {
                t.decide(Choice::Policy {
                    nation: 0,
                    policy: p,
                    value: Some(now[p as usize] + d),
                });
            }
        }
        go(&mut t, from + 2.0);
        for &(p, _) in add {
            t.decide(Choice::Policy {
                nation: 0,
                policy: p,
                value: Some(now[p as usize]),
            });
        }
        go(&mut t, from + 3.0);
        let get = |s| {
            let v: Vec<f64> = t
                .branch()
                .rows
                .iter()
                .filter(|r| r.year > from)
                .filter_map(|r| Timeline::value(r, Some(0), s))
                .collect();
            v.iter().sum::<f64>() / v.len() as f64
        };
        runs.push([
            get(S::Gdp),
            get(S::Unemployment),
            get(S::Inflation),
            get(S::InterestRate),
        ]);
    }
    [
        runs[1][0] / runs[0][0] - 1.0,
        runs[1][1] - runs[0][1],
        runs[1][2] - runs[0][2],
        runs[1][3] - runs[0][3],
    ]
}

fn main() {
    let cases: [Case; 5] = [
        (
            "Spend 2% of GDP, borrowed (estimate 0.8 per $)",
            false,
            &[(P::Deficit, 0.02), (P::Stimulus, 0.02)],
            0.02,
        ),
        (
            "Same in a slump (estimate 1.4 per $)",
            true,
            &[(P::Deficit, 0.02), (P::Stimulus, 0.02)],
            0.02,
        ),
        (
            "Checks of 2% of GDP, borrowed (estimate 0.4 to 0.8)",
            false,
            &[(P::Deficit, 0.02), (P::Checks, 0.02)],
            0.02,
        ),
        (
            "Same in a slump",
            true,
            &[(P::Deficit, 0.02), (P::Checks, 0.02)],
            0.02,
        ),
        (
            "Bond buying of 5% of GDP a year in a slump",
            true,
            &[(P::Qe, 0.05)],
            0.05,
        ),
    ];
    for (name, slump, add, size) in cases {
        let seeds = 10;
        let v: Vec<[f64; 4]> = std::thread::scope(|s| {
            let h: Vec<_> = (1..=seeds)
                .map(|k| s.spawn(move || answer(k, slump, add)))
                .collect();
            h.into_iter().map(|x| x.join().unwrap()).collect()
        });
        let mean = |i: usize| v.iter().map(|x| x[i]).sum::<f64>() / v.len() as f64;
        // Output is averaged over three years, the money is spent over two.
        let mut each: Vec<f64> = v.iter().map(|x| x[0] * 3.0 / (2.0 * size)).collect();
        each.sort_by(f64::total_cmp);
        println!(
            "{name}\n  output per $ {:+.2} (range {:+.2} to {:+.2}), unemployment {:+.2} points, inflation {:+.2}, rate {:+.2}",
            mean(0) * 3.0 / (2.0 * size), each[0], each[each.len() - 1],
            mean(1) * 100.0, mean(2) * 100.0, mean(3) * 100.0
        );
    }
}
