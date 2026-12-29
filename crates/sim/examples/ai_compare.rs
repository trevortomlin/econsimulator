//! Compares AI presets and policy responses from the same 2025 starting point.
use econ_sim::policy::P;
use econ_sim::stats::{world, S};
use econ_sim::{AiParams, Config, Start, World};

/// Name, AI preset and fixed policies.
type Run = (&'static str, usize, &'static [(P, f64)]);

fn main() {
    let seed = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(1);
    let runs: [Run; 9] = [
        ("no AI", 0, &[]),
        ("gradual", 1, &[]),
        ("office", 2, &[]),
        ("office+robots", 3, &[]),
        ("expensive", 4, &[]),
        (
            "office+robots, no response",
            3,
            &[
                (P::Ubi, 0.0),
                (P::Unemployment, 0.0),
                (P::WorkWeek, 40.0),
                (P::WealthFund, 0.0),
                (P::JobGuarantee, 0.0),
                (P::WageSubsidy, 0.0),
                (P::NegativeTax, 0.0),
            ],
        ),
        ("office+robots, UBI 30%", 3, &[(P::Ubi, 0.3)]),
        ("office+robots, fund 4%", 3, &[(P::WealthFund, 0.04)]),
        ("office, AI capped 20%", 2, &[(P::AiOfficeCap, 0.2)]),
    ];
    std::thread::scope(|scope| {
        let hs: Vec<_> = runs.iter().map(|&(name, preset, rules)| scope.spawn(move || {
            let mut out = format!("{name}\n");
            let mut w = World::new(&Config { seed, start: Start::AiEra, ai: AiParams::PRESETS[preset].1, ..Default::default() });
            for i in 0..w.nations.len() {
                for &(p, v) in rules { w.set_policy(i as u8, p, Some(v)); }
            }
            for y in [2030.0, 2040.0, 2050.0, 2070.0] {
                while w.year < y { w.step(); w.events.clear(); }
                let v = world(&w.nations);
                let g = |s: S| v[s as usize];
                out += &format!("  {y} gdp/p {:>7.0} unemp {:.2} office {:.2} wage {:>6.0} low {:>6.0} clerk {:>6.0} labSh {:.2} gini {:.2} living {:>5.1} unrest {:.2} infl {:+.3} tax {:.2} debt {:.2} aiO {:.2} aiP {:.2} pub {:.2}\n",
                    g(S::GdpPerHead), g(S::Unemployment), g(S::OfficeUnemployment), g(S::RealWage), g(S::LaborerWage), g(S::OfficeWage), g(S::LaborShare), g(S::Gini), g(S::LivingBottom), g(S::Unrest), g(S::Inflation), g(S::TaxShare), g(S::DebtRatio), g(S::AiOffice), g(S::AiPhysical), g(S::PublicOwnership));
            }
            out
        })).collect();
        for h in hs {
            print!("{}", h.join().unwrap());
        }
    });
}
