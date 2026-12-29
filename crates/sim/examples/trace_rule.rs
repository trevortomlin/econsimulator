//! Prints yearly figures for one rule set to one level against current law:
//! `trace_rule NAME LEVEL [seed]`.

use econ_sim::experiments::{apply, REFORM_YEAR};
use econ_sim::history::History;
use econ_sim::policy::{ALL, POLICIES};
use econ_sim::stats::S;
use econ_sim::{Config, Timeline};

fn main() {
    let mut args = std::env::args().skip(1);
    let name = args.next().expect("usage: trace_rule NAME LEVEL [seed]");
    let level: f64 = args.next().and_then(|x| x.parse().ok()).expect("a level");
    let seed: u64 = args.next().and_then(|x| x.parse().ok()).unwrap_or(1);
    let p = *ALL
        .iter()
        .find(|&&p| POLICIES[p as usize].name == name)
        .expect("a policy name");
    for set in [None, Some((p, level))] {
        let mut cfg = Config::replay(History::Today);
        (cfg.seed, cfg.future.risk) = (seed, 0.0);
        let mut t = Timeline::new(cfg);
        println!("{set:?}\nyear   gdp/head  jobless  infl   rate   debt   deficit  tax   central  invest  unpaid");
        for year in 2026..=2046 {
            while t.world.year < year as f64 - 1e-6 {
                if (t.world.year - REFORM_YEAR).abs() < 0.04 {
                    apply(&mut t, 0, set.as_slice());
                }
                t.advance();
            }
            let n = &t.world.nations[0];
            let g = |s: S| n.stats[s as usize];
            println!(
                "{year} {:8.0} {:8.3} {:+.3} {:.3} {:7.3} {:+.3} {:7.3} {:7.3} {:7.3} {:7.3}",
                g(S::GdpPerHead),
                g(S::Unemployment),
                g(S::Inflation),
                g(S::InterestRate),
                g(S::DebtRatio),
                g(S::Deficit),
                g(S::TaxShare),
                n.debt_central / n.flows.gdp,
                g(S::Investment),
                g(S::Unpaid)
            );
        }
        for e in t.world.events.iter().filter(|e| e.nation == 0) {
            println!("  {:.1} {}", e.year, e.text);
        }
    }
}
