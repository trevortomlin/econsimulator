//! Replays a real period and scores it against the record: `replay PERIOD [years|scores]`.
//!
//! `replay csv [SEEDS]` prints every yearly value of every period for several worlds instead.
//! `replay abroad` and `replay csv [SEEDS] abroad` do the same for the other countries.
use econ_sim::history::{History, Score};
use econ_sim::{Config, Timeline};
use rayon::prelude::*;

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

fn csv(h: History, seed: u64) -> String {
    let mut out = String::new();
    for s in run(h, seed).0 {
        for (y, real, sim) in &s.points {
            out += &format!(
                "{},{seed},{},{y:.0},{real:.5},{sim:.5}\n",
                h.key(),
                s.series
            );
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
        None if first == "abroad" || a.get(2).is_some_and(|x| x == "abroad") => {
            History::ABROAD.to_vec()
        }
        None => History::ALL.to_vec(),
    };
    if table {
        println!("period,seed,series,year,real,simulated");
    }
    let out: Vec<String> = if table {
        let jobs: Vec<(History, u64)> = list
            .iter()
            .flat_map(|&h| (1..=seeds).map(move |k| (h, k)))
            .collect();
        let each = jobs.par_iter().with_max_len(1);
        each.map(|&(h, k)| csv(h, k)).collect()
    } else {
        list.par_iter().map(|&h| text(h, years)).collect()
    };
    print!("{}", out.concat());
}
