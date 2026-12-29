//! Short-run behavior of single nations. World averages hide trouble inside one country.
//! Arguments: `detail` prints every fifth year as well.
use econ_sim::stats::S;
use econ_sim::{Config, Start, Timeline};

fn main() {
    let detail = std::env::args().nth(1).as_deref() == Some("detail");
    let runs = [
        (Start::Industrial, 1),
        (Start::Industrial, 2),
        (Start::Modern, 1),
        (Start::Modern, 2),
        (Start::AiEra, 1),
    ];
    let show = |(start, seed)| {
        let mut t = Timeline::new(Config {
            start,
            seed,
            ..Default::default()
        });
        let y0 = t.world.year;
        while t.world.year < y0 + 50.0 {
            t.advance();
            let e = t.world.money_error();
            assert!(e < 1e-4, "{start:?} money error {e} in {}", t.world.year);
        }
        let mut out = format!("{start:?} {seed}\n  nation            growth  sd   worst | infl   sd  | unemp max | debt  tax  | credit home hpmin hpmax | mood- M/Y  inv  gini\n");
        for (i, n) in t.world.nations.iter().enumerate() {
            let get = |s: S| -> Vec<f64> {
                t.branch()
                    .rows
                    .iter()
                    .filter_map(|r| Timeline::value(r, Some(i), s))
                    .collect()
            };
            let gdp = get(S::GdpPerHead);
            let k = (1.0 / t.world.dt()).round() as usize;
            if gdp.len() < 20 * k {
                continue;
            }
            let growth: Vec<f64> = gdp
                .windows(k + 1)
                .map(|w| (w[k] / w[0].max(1e-9)).ln())
                .collect();
            let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
            let sd = |v: &[f64]| {
                let m = mean(v);
                mean(&v.iter().map(|x| (x - m).powi(2)).collect::<Vec<_>>()).sqrt()
            };
            let max = |v: &[f64]| v.iter().cloned().fold(f64::MIN, f64::max);
            let min = |v: &[f64]| v.iter().cloned().fold(f64::MAX, f64::min);
            let (inf, un, hp) = (get(S::Inflation), get(S::Unemployment), get(S::HousePrice));
            out += &format!("  {:<9} {:<13} {:+.3} {:.3} {:+.3} | {:+.3} {:.3} | {:.3} {:.3} | {:.2} {:.2} | {:.2} {:.2} {:.2} {:.2} | {:.2} {:.2} {:.3} {:.2}\n",
                n.name, format!("{:?}", n.gov), mean(&growth), sd(&growth), min(&growth), mean(&inf), sd(&inf), mean(&un), max(&un),
                get(S::DebtRatio).last().unwrap(), mean(&get(S::TaxShare)), mean(&get(S::CreditRatio)), mean(&get(S::HomeDebt)), min(&hp), max(&hp),
                min(&get(S::Confidence)), mean(&get(S::MoneyStock)), mean(&get(S::Investment)), mean(&get(S::Gini)));
            if detail {
                for r in t.branch().rows.iter().step_by(5 * k) {
                    let g = |s| Timeline::value(r, Some(i), s).unwrap_or(0.0);
                    out += &format!("      {:.0} gdp {:6.0} un {:.3} inf {:+.3} rate {:.3} debt {:.2} def {:+.3} tax {:.2} home {:.2} hp {:.2} mood {:.2} M {:.2} inv {:.3}\n",
                        r.year, g(S::GdpPerHead), g(S::Unemployment), g(S::Inflation), g(S::InterestRate), g(S::DebtRatio), g(S::Deficit), g(S::TaxShare), g(S::HomeDebt), g(S::HousePrice), g(S::Confidence), g(S::MoneyStock), g(S::Investment));
                }
            }
        }
        print!("{out}");
    };
    std::thread::scope(|sc| {
        runs.map(|r| sc.spawn(move || show(r)))
            .into_iter()
            .for_each(|h| h.join().unwrap())
    });
}
