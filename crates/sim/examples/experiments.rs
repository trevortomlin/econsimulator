//! Runs the experiments and prints markdown tables: `experiments [replay|whatif|models|future] [seeds]`.
//!
//! Every run is paired with a baseline that has the same seed and history up to the change, so
//! differences come from the policy. Tables give the median over seeds and the full range.

use econ_sim::experiments::{MODELS, WHAT_IFS};
use econ_sim::future::FutureParams;
use econ_sim::history::{History, Scale};
use econ_sim::policy::P;
use econ_sim::stats::S;
use econ_sim::timeline::Branch;
use econ_sim::{Choice, Config, Start, Timeline};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

/// Name, assumptions and policies of a future.
type Case = (&'static str, FutureParams, Vec<(P, f64)>);

/// Runs jobs on a few threads and returns results in order.
fn pool<T: Send, J: Sync>(jobs: &[J], work: impl Fn(&J) -> T + Sync) -> Vec<T> {
    let next = AtomicUsize::new(0);
    let done: Mutex<Vec<(usize, T)>> = Mutex::new(Vec::new());
    std::thread::scope(|sc| {
        for _ in 0..6 {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(j) = jobs.get(i) else { break };
                let x = work(j);
                done.lock().unwrap().push((i, x));
            });
        }
    });
    let mut v = done.into_inner().unwrap();
    v.sort_by_key(|x| x.0);
    v.into_iter().map(|x| x.1).collect()
}

fn series(b: &Branch, who: Option<usize>, s: S, from: f64, to: f64) -> Vec<f64> {
    b.rows
        .iter()
        .filter(|r| r.year > from && r.year <= to + 1e-6)
        .filter_map(|r| Timeline::value(r, who, s))
        .collect()
}

fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / v.len().max(1) as f64
}

fn sd(v: &[f64]) -> f64 {
    let m = mean(v);
    mean(&v.iter().map(|x| (x - m).powi(2)).collect::<Vec<_>>()).sqrt()
}

fn top(v: &[f64]) -> f64 {
    v.iter().copied().fold(f64::MIN, f64::max)
}

/// Spread of yearly growth.
fn wobble(v: &[f64], steps: usize) -> f64 {
    let g: Vec<f64> = v
        .windows(steps + 1)
        .map(|w| (w[steps] / w[0].max(1e-9)).ln())
        .collect();
    sd(&g)
}

/// Median with the lowest and highest value.
fn spread(mut v: Vec<f64>, f: impl Fn(f64) -> String) -> String {
    v.sort_by(f64::total_cmp);
    let mid = 0.5 * (v[v.len() / 2] + v[(v.len() - 1) / 2]);
    format!("{} ({} to {})", f(mid), f(v[0]), f(v[v.len() - 1]))
}

fn pct(x: f64) -> String {
    format!("{:.1}%", x * 100.0)
}

fn signed(x: f64) -> String {
    format!("{:+.1}%", x * 100.0)
}

fn finish(t: &mut Timeline, year: f64) {
    while t.world.year < year - 1e-6 {
        t.advance();
    }
}

fn replay(seeds: u64) {
    println!("### Replays against the record\n\nTypical gap from the real value, and correlation of yearly changes.\n");
    for h in History::ALL {
        let jobs: Vec<u64> = (1..=seeds).collect();
        let runs = pool(&jobs, |&seed| {
            let mut t = Timeline::new(Config {
                seed,
                ..Config::replay(h)
            });
            finish(&mut t, h.span().1);
            h.compare(t.branch())
        });
        println!(
            "**{}**\n\n| Series | Gap | Moves together |\n|---|---|---|",
            h.name()
        );
        for i in 0..runs[0].len() {
            let s = &runs[0][i];
            let gap = |x: f64| match s.scale {
                Scale::Index => format!("{x:.0} index points"),
                Scale::Level if s.stat == S::Gini => format!("{x:.2}"),
                Scale::Level => format!("{:.1} points", x * 100.0),
            };
            println!(
                "| {} | {} | {} |",
                s.stat.name(),
                spread(runs.iter().map(|r| r[i].error).collect(), gap),
                spread(runs.iter().map(|r| r[i].moves).collect(), |x| format!(
                    "{x:+.2}"
                ))
            );
        }
        println!();
    }
}

fn what_if(seeds: u64) {
    println!("### What if history had gone differently\n\nEach row against the same seed without the change.\n");
    println!("| Period | Change | Income 2 years on | Income 5 years on | Income at the end | Peak unemployment, change | Mean inflation, change | Public debt at the end, change |\n|---|---|---|---|---|---|---|---|");
    let jobs: Vec<(usize, u64)> = (0..WHAT_IFS.len())
        .flat_map(|i| (1..=seeds).map(move |s| (i, s)))
        .collect();
    let out = pool(&jobs, |&(i, seed)| {
        let x = &WHAT_IFS[i];
        let end = x.end();
        let mut t = Timeline::new(Config {
            seed,
            ..Config::replay(x.period)
        });
        finish(&mut t, end);
        x.run(&mut t, end);
        let us = Some(0);
        let far = (x.year + 10.0).min(end);
        let diff = |f: &dyn Fn(&Branch) -> f64| (f(&t.branches[0]), f(&t.branches[1]));
        let at = |y: f64| {
            let (a, b) = diff(&|b| mean(&series(b, us, S::GdpPerHead, y - 1.0, y)));
            b / a - 1.0
        };
        let (ua, ub) = diff(&|b| top(&series(b, us, S::Unemployment, x.year, far)));
        let (ia, ib) = diff(&|b| mean(&series(b, us, S::Inflation, x.year, end)));
        let (da, db) = diff(&|b| mean(&series(b, us, S::DebtRatio, end - 1.0, end)));
        [
            at((x.year + 2.0).min(end)),
            at((x.year + 5.0).min(end)),
            at(end),
            ub - ua,
            ib - ia,
            db - da,
        ]
    });
    for (i, x) in WHAT_IFS.iter().enumerate() {
        let mine: Vec<_> = jobs
            .iter()
            .zip(&out)
            .filter(|(j, _)| j.0 == i)
            .map(|(_, o)| o)
            .collect();
        let col = |k: usize| spread(mine.iter().map(|o| o[k]).collect(), signed);
        println!(
            "| {} | {} | {} | {} | {} | {} | {} | {} |",
            x.period.key(),
            x.name,
            col(0),
            col(1),
            col(2),
            col(3),
            col(4),
            col(5)
        );
    }
    println!();
}

fn models(seeds: u64) {
    println!("### Economic models side by side\n\nInvented modern world, 1970 to 2050, the model applied to every nation. World averages.\n");
    println!("| Model | Income in 2050 against normal policy | Growth swings | Unemployment | Inflation | Gini | Life expectancy |\n|---|---|---|---|---|---|---|");
    let jobs: Vec<u64> = (1..=seeds).collect();
    let runs = pool(&jobs, |&seed| {
        let mut out = Vec::new();
        for m in 0..=MODELS.len() {
            let mut t = Timeline::new(Config {
                seed,
                start: Start::Modern,
                width: 70,
                height: 40,
                nations: 6,
                max_firms: 4000,
                ..Default::default()
            });
            if m > 0 {
                for nation in 0..t.world.nations.len() as u8 {
                    econ_sim::experiments::apply(&mut t, nation, MODELS[m - 1].set);
                }
            }
            finish(&mut t, 2050.0);
            let b = t.branch();
            let get = |s| series(b, None, s, 1980.0, 2050.0);
            let swings: Vec<f64> = (0..6)
                .map(|i| series(b, Some(i), S::GdpPerHead, 1980.0, 2050.0))
                .filter(|v| v.len() > 500)
                .map(|v| wobble(&v, 12))
                .collect();
            out.push([
                mean(&series(b, None, S::GdpPerHead, 2049.0, 2050.0)),
                mean(&swings),
                mean(&get(S::Unemployment)),
                mean(&get(S::Inflation)),
                mean(&get(S::Gini)),
                mean(&series(b, None, S::LifeExpectancy, 2040.0, 2050.0)),
            ]);
        }
        out
    });
    for m in 0..=MODELS.len() {
        let col = |k: usize| runs.iter().map(|r| r[m][k]).collect::<Vec<f64>>();
        println!(
            "| {} | {} | {} | {} | {} | {} | {} |",
            if m == 0 {
                "Normal policy"
            } else {
                MODELS[m - 1].name
            },
            spread(
                runs.iter().map(|r| r[m][0] / r[0][0] - 1.0).collect(),
                signed
            ),
            spread(col(1), pct),
            spread(col(2), pct),
            spread(col(3), pct),
            spread(col(4), |x| format!("{x:.2}")),
            spread(col(5), |x| format!("{x:.0}"))
        );
    }
    println!();
}

fn future(seeds: u64) {
    let d = FutureParams::default();
    let harsh = FutureParams { damage: 0.015, ..d };
    let wired = FutureParams {
        implant_gain: 0.2,
        ..d
    };
    let cases: Vec<Case> = vec![
        ("As expected", d, vec![]),
        (
            "Green push",
            d,
            vec![(P::CarbonTax, 0.8), (P::GreenSubsidy, 0.015)],
        ),
        (
            "No climate policy",
            d,
            vec![(P::CarbonTax, 0.0), (P::GreenSubsidy, 0.0)],
        ),
        (
            "Harsh climate damage",
            harsh,
            vec![(P::CarbonTax, 0.0), (P::GreenSubsidy, 0.0)],
        ),
        (
            "Harsh damage, green push",
            harsh,
            vec![(P::CarbonTax, 0.8), (P::GreenSubsidy, 0.015)],
        ),
        ("Space race", d, vec![(P::SpaceProgram, 0.03)]),
        (
            "Implants raise output 20%",
            wired,
            vec![(P::NeuralAccess, 0.0)],
        ),
        (
            "Same, paid by the state",
            wired,
            vec![(P::NeuralAccess, 1.0)],
        ),
        (
            "Aging slowed by half",
            FutureParams {
                longevity: 0.5,
                ..d
            },
            vec![],
        ),
    ];
    println!("### The future\n\nAI era start, 2025 to 2100, applied to every nation. World averages in 2100.\n");
    println!("| Case | Income against expected | Warming | Clean energy | Launch cost, $/kg | Implants | Gini | Life expectancy |\n|---|---|---|---|---|---|---|---|");
    let jobs: Vec<u64> = (1..=seeds).collect();
    let runs = pool(&jobs, |&seed| {
        cases
            .iter()
            .map(|(_, p, set)| {
                let mut t = Timeline::new(Config {
                    seed,
                    start: Start::AiEra,
                    width: 70,
                    height: 40,
                    nations: 6,
                    max_firms: 4000,
                    ..Default::default()
                });
                t.decide(Choice::Future(*p));
                for nation in 0..t.world.nations.len() as u8 {
                    econ_sim::experiments::apply(&mut t, nation, set);
                }
                finish(&mut t, 2100.0);
                let g = |s| mean(&series(t.branch(), None, s, 2098.0, 2100.0));
                [
                    g(S::GdpPerHead),
                    g(S::Warming),
                    g(S::CleanShare),
                    g(S::LaunchCost),
                    g(S::Implants),
                    g(S::Gini),
                    g(S::LifeExpectancy),
                ]
            })
            .collect::<Vec<_>>()
    });
    for (m, case) in cases.iter().enumerate() {
        let col = |k: usize| runs.iter().map(|r| r[m][k]).collect::<Vec<f64>>();
        println!(
            "| {} | {} | {} | {} | {} | {} | {} | {} |",
            case.0,
            spread(
                runs.iter().map(|r| r[m][0] / r[0][0] - 1.0).collect(),
                signed
            ),
            spread(col(1), |x| format!("{x:.1} C")),
            spread(col(2), pct),
            spread(col(3), |x| format!("{x:.0}")),
            spread(col(4), pct),
            spread(col(5), |x| format!("{x:.2}")),
            spread(col(6), |x| format!("{x:.0}"))
        );
    }
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let seeds = a.get(1).and_then(|x| x.parse().ok()).unwrap_or(6);
    let all = a.is_empty();
    let on = |k: &str| all || a[0] == k;
    if on("replay") {
        replay(seeds)
    }
    if on("whatif") {
        what_if(seeds)
    }
    if on("models") {
        models(seeds)
    }
    if on("future") {
        future(seeds)
    }
}
