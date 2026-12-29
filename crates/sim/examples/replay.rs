//! Replays a real period and scores it against the record: `replay PERIOD [years|scores]`.
//!
//! `replay csv [SEEDS]` prints every yearly value of every period for several worlds instead.
use econ_sim::history::{History, Score};
use econ_sim::{Config, Timeline};

fn run(h: History, seed: u64) -> (Vec<Score>, f64) {
    let mut t = Timeline::new(Config {
        seed,
        ..Config::replay(h)
    });
    while t.world.year < h.span().1 {
        t.advance();
    }
    (h.compare(t.branch()), t.world.money_error())
}

fn text(h: History, years: bool) -> String {
    let (scores, error) = run(h, 1);
    let mut out = format!("== {} (books off by {error:.0e})\n", h.name());
    for s in &scores {
        out += &format!(
            "{:<24} error {:>7.3}  moves together {:+.2}\n",
            s.series, s.error, s.moves
        );
        if years {
            for (y, real, sim) in &s.points {
                out += &format!("   {y:.0} real {real:8.3} sim {sim:8.3}\n");
            }
        }
    }
    out
}

fn csv(h: History, seeds: u64) -> String {
    let mut out = String::new();
    for seed in 1..=seeds {
        for s in run(h, seed).0 {
            for (y, real, sim) in &s.points {
                out += &format!(
                    "{},{seed},{},{y:.0},{real:.5},{sim:.5}\n",
                    h.key(),
                    s.series
                );
            }
        }
    }
    out
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let first = a.first().map_or("", |x| x);
    let table = first == "csv";
    let seeds = a.get(1).and_then(|x| x.parse().ok()).unwrap_or(20);
    let years = a.get(1).is_some_and(|x| x == "years");
    let list: Vec<History> = match History::from_key(first) {
        Some(h) => vec![h],
        None => History::ALL.to_vec(),
    };
    if table {
        println!("period,seed,series,year,real,simulated");
    }
    std::thread::scope(|sc| {
        let runs: Vec<_> = list
            .into_iter()
            .map(|h| sc.spawn(move || if table { csv(h, seeds) } else { text(h, years) }))
            .collect();
        for r in runs {
            print!("{}", r.join().unwrap());
        }
    });
}
