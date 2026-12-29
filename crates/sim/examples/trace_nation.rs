//! Year by year figures for one nation: `trace_nation START SEED NAME FROM TO`.
use econ_sim::stats::S;
use econ_sim::{Config, Start, Timeline};

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let start = match a[0].as_str() {
        "industrial" => Start::Industrial,
        "modern" => Start::Modern,
        "ai" => Start::AiEra,
        _ => Start::StoneAge,
    };
    let (from, to): (f64, f64) = (a[3].parse().unwrap(), a[4].parse().unwrap());
    let mut t = Timeline::new(Config {
        start,
        seed: a[1].parse().unwrap(),
        ..Default::default()
    });
    let i = t
        .world
        .nations
        .iter()
        .position(|n| n.name == a[2])
        .expect("no such nation");
    while t.world.year < to {
        t.advance();
        let n = &t.world.nations[i];
        if t.world.year < from {
            continue;
        }
        let r = t.branch().rows.last().unwrap();
        let g = |s| Timeline::value(r, Some(i), s).unwrap_or(0.0);
        let bank: f64 = n.banks.iter().map(|b| b.equity).sum::<f64>() / n.flows.gdp;
        println!(
            "{:.2} gdp {:6.0} un {:.3} inf {:+.3} pl {:.2} rate {:.3} debt {:.2} tax {:.2} home {:.2} mood {:.2} panic {:.2} M {:.2} pool {:+.2} trs {:+.2} bankeq {:+.3} n {} base {:.2} inv {:.3} land {} fill {:.2?}",
            r.year, g(S::GdpPerHead), g(S::Unemployment), g(S::Inflation), n.price_index, g(S::InterestRate), g(S::DebtRatio), g(S::TaxShare),
            g(S::HomeDebt), n.mood, n.panic, g(S::MoneyStock), n.pool / n.flows.gdp, n.treasury / n.flows.gdp, bank, n.banks.len(),
            n.base_money / n.flows.gdp, g(S::Investment), t.world.regions.iter().filter(|r| r.owner as usize == i).count(), n.fill
        );
    }
}
