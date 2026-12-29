//! Quarterly inner figures of the replayed country: `trace_replay PERIOD [every n steps]`.
use econ_sim::history::History;
use econ_sim::{Config, Timeline};

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let h = History::from_key(&a[0]).expect("unknown period");
    let every: u32 = a.get(1).and_then(|x| x.parse().ok()).unwrap_or(6);
    let mut t = Timeline::new(Config::replay(h));
    while t.world.year < h.span().1 {
        if t.step.is_multiple_of(every) {
            let n = &t.world.nations[0];
            let y = n.flows.gdp;
            let labor: f64 = t
                .world
                .regions
                .iter()
                .filter(|r| r.owner == 0)
                .flat_map(|r| r.labor)
                .sum();
            let loans: f64 = n.banks.iter().map(|b| b.loans).sum();
            let eq: f64 = n.banks.iter().map(|b| b.equity).sum();
            let cash: f64 = n.firms.iter().map(|f| f.cash).sum();
            let cap: f64 = n.firms.iter().map(|f| f.capital * n.price[5]).sum();
            let stock: f64 = n
                .firms
                .iter()
                .map(|f| f.inventory * n.price[f.sector as usize])
                .sum();
            let prof: f64 = n
                .firms
                .iter()
                .map(|f| f.profit_rate * f.capital)
                .sum::<f64>()
                / n.firms.iter().map(|f| f.capital).sum::<f64>();
            println!("{:.2} rgdp {:.3e} un {:.3} inf {:+.3} rate {:.3} | M {:.2} base {:.2} loans {:.2} home {:.2} bonds {:.2} eq {:.3} | firm {:.2} pool {:+.2} trs {:+.2} | debt {:.2} cb {:.2} tax {:.2} sp {:.2} want {:.2} eff {:.2} | inv {:.3} K/Y {:.2} inventory {:.2} prof {:.3} mood {:.2} panic {:.2} hp {:.2} x {:.3} m {:.3}",
                t.world.year, n.flows.real_gdp, n.flows.jobless / labor, n.inflation, n.policy_rate, n.money(&t.world.regions) / y, n.base_money / y, loans / y,
                n.home_debt.iter().sum::<f64>() / y, n.banks.iter().map(|b| b.bonds).sum::<f64>() / y, eq / y, cash / y, n.pool / y, n.treasury / y,
                n.debt_public / y, n.debt_central / y, n.flows.revenue / y, n.flows.spending / y, n.flows.wanted / y, n.tax_effort,
                n.flows.investment / y, cap / y, stock / y, prof, n.mood, n.panic, n.house_price, n.flows.exports / y, n.flows.imports / y);
        }
        t.advance();
    }
}
