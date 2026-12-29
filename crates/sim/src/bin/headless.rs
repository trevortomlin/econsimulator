//! Runs a world without graphics and prints a table. Used for calibration and speed checks.
//!
//! Usage: `headless [seed] [stone|industrial|modern|ai] [end year] [preset] [rows]`

use econ_sim::stats::{world, S};
use econ_sim::{AiParams, Config, Start, World};

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let get = |i: usize, d: &str| a.get(i).cloned().unwrap_or_else(|| d.to_string());
    let start = match get(1, "stone").as_str() {
        "industrial" => Start::Industrial,
        "modern" => Start::Modern,
        "ai" => Start::AiEra,
        _ => Start::StoneAge,
    };
    let preset: usize = get(3, "1")
        .parse()
        .unwrap_or(1)
        .min(AiParams::PRESETS.len() - 1);
    let cfg = Config {
        seed: get(0, "1").parse().unwrap_or(1),
        start,
        ai: AiParams::PRESETS[preset].1,
        ..Config::default()
    };
    let end: f64 = get(2, "2100").parse().unwrap_or(2100.0);
    let rows: f64 = get(4, "30").parse().unwrap_or(30.0);
    let t0 = std::time::Instant::now();
    let mut w = World::new(&cfg);
    let every = (end - w.year) / rows;
    let mut next = w.year;
    let mut steps = 0u64;
    let mut worst = 0.0f64;
    println!(
        "{:>6} {:>6} {:>7} {:>5} {:>5} {:>5} {:>5} {:>6} {:>5} {:>5} {:>5} {:>5} {:>5} {:>5} {:>5} {:>5} {:>5} {:>5} {:>4} {:>5} {:>3} {:>3} {:>5}",
        "year", "popM", "gdp/p", "unem", "offU", "gini", "labSh", "infl", "debt", "tax", "trade",
        "inv", "farm", "lit", "life", "unrst", "food", "tech", "warm", "firms", "nat", "war", "ai"
    );
    while w.year < end {
        if w.year >= next {
            next += every;
            let v = world(&w.nations);
            let g = |s: S| v[s as usize];
            println!(
                "{:>6.0} {:>6.1} {:>7.0} {:>5.2} {:>5.2} {:>5.2} {:>5.2} {:>6.3} {:>5.2} {:>5.2} {:>5.2} {:>5.2} {:>5.2} {:>5.2} {:>5.0} {:>5.2} {:>5.2} {:>5.1} {:>4.1} {:>5} {:>3} {:>3} {:>5.2}",
                w.year, g(S::Population) / 1e6, g(S::GdpPerHead), g(S::Unemployment),
                g(S::OfficeUnemployment), g(S::Gini), g(S::LaborShare), g(S::Inflation),
                g(S::DebtRatio), g(S::TaxShare), g(S::TradeShare), g(S::Investment),
                g(S::FarmShare), g(S::Literacy), g(S::LifeExpectancy), g(S::Unrest), g(S::Food),
                g(S::Techs), w.warming, g(S::Firms), w.nations.iter().filter(|n| n.alive).count(),
                w.wars.len(), g(S::AiOffice)
            );
            if std::env::var("DETAIL").is_ok() {
                for n in w.nations.iter().filter(|n| n.alive).take(3) {
                    println!(
                        "   {} {:?} p={:.2?} fill={:.2?} sec={:.2?} e={:.0} loans={:.2} pool={:.2} tre={:.2} co2={:.0} em={:.2e}",
                        n.name, n.gov, n.price, n.fill,
                        n.flows.sector.map(|x| x / n.flows.gdp), n.tax_effort,
                        n.banks.iter().map(|b| b.loans).sum::<f64>() / n.flows.gdp,
                        n.pool / n.flows.gdp, n.treasury / n.flows.gdp, w.co2, n.flows.emissions
                    );
                }
            }
        }
        w.step();
        if std::env::var("EVENTS").is_ok() {
            for e in &w.events {
                println!(
                    "   {:.0} {} {}",
                    e.year, w.nations[e.nation as usize].name, e.text
                );
            }
        }
        w.events.clear();
        steps += 1;
        let error = w.money_error();
        if !error.is_finite() || error > 1e-3 {
            println!("books broke in year {:.1}, error {error:.2e}", w.year);
            for n in w.nations.iter().filter(|n| n.alive) {
                let (held, issued) = (n.money(&w.regions), n.money_issued());
                if (held - issued).abs() < 1e-3 * held.abs().max(1.0) {
                    continue;
                }
                let regs: Vec<_> = w.regions.iter().filter(|r| r.owner == n.id).collect();
                println!(
                    "  {} {:?} held {held:.3e} issued {issued:.3e} base {:.3e} pool {:.3e} importer {:.3e} treasury {:.3e} pops {:.3e} firms {:.3e} gdp {:.3e} regions {} people {:.0} price {:?} fx {:.2e} shares {:.2e}",
                    n.name, n.gov, n.base_money, n.pool, n.importer_cash, n.treasury,
                    regs.iter().flat_map(|r| &r.pop).map(|q| q.money).sum::<f64>(),
                    n.firms.iter().map(|f| f.cash).sum::<f64>(), n.flows.gdp, regs.len(),
                    regs.iter().map(|r| r.people()).sum::<f64>(), n.price, n.exchange, n.share_price
                );
            }
            std::process::exit(1);
        }
        worst = worst.max(error);
    }
    println!(
        "{steps} steps in {:.2?}, worst money error {worst:.2e}",
        t0.elapsed()
    );
}
