//! Projects America from 2025 and prints one row per five years: `today [seeds] [risk]`.

use econ_sim::history::History;
use econ_sim::local::{Local, NA};
use econ_sim::stats::S;
use econ_sim::{Config, Timeline};

fn main() {
    let mut args = std::env::args().skip(1);
    let seeds: u64 = args.next().and_then(|x| x.parse().ok()).unwrap_or(2);
    let risk: f64 = args.next().and_then(|x| x.parse().ok()).unwrap_or(1.0);
    for seed in 1..=seeds {
        let mut cfg = Config::replay(History::Today);
        cfg.seed = seed;
        cfg.future.risk = risk;
        let mut t = Timeline::new(cfg);
        println!("seed {seed}\nyear  gdp  /head  un   infl  rate  debt  int   tax   spend defi  homed gini labsh price rent build short old  fund power$ TWh  nuc  clean");
        for year in (2025..=2060).step_by(5) {
            while t.world.year < year as f64 - 1e-6 {
                t.advance();
            }
            let n = &t.world.nations[0];
            let g = |s: S| n.stats[s as usize] as f64;
            println!(
                "{year} {:5.2} {:6.0} {:.3} {:+.3} {:.3} {:.2} {:.3} {:.3} {:.3} {:+.3} {:.2} {:.2} {:.2} {:.2} {:.2} {:.4} {:.3} {:.3} {:.3} {:.2} {:5.0} {:.3} {:.3}",
                g(S::Gdp) / 1e12, g(S::GdpPerHead), g(S::Unemployment), g(S::Inflation),
                g(S::InterestRate), g(S::DebtRatio), g(S::Interest), g(S::TaxShare),
                n.flows.spending / n.flows.gdp, g(S::Deficit), g(S::HomeDebt), g(S::Gini),
                g(S::LaborShare), g(S::HomeCost), g(S::Rent), g(S::HomesBuilt),
                g(S::HomeShortage), g(S::Elderly), g(S::PensionFund), g(S::PowerPrice),
                g(S::PowerDemand), g(S::NuclearPower), g(S::CleanPower)
            );
        }
        let l = t.world.nations[0].local.as_ref().unwrap();
        for a in 0..NA {
            let x = &l.areas[a];
            println!(
                "  {:18} people {:.2} income {:.2} homes {:.2} rent {:.2} price {:.2}",
                Local::name(a),
                x.people,
                x.income,
                x.homes,
                x.rent,
                x.price
            );
        }
    }
}
