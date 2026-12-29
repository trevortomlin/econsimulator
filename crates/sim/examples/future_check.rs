//! World averages of the future technologies by decade.
use econ_sim::stats::S;
use econ_sim::{Config, Start, Timeline};

fn main() {
    let mut t = Timeline::new(Config {
        start: Start::AiEra,
        ..Default::default()
    });
    while t.world.year < 2100.0 {
        t.advance();
    }
    for r in t.branch().rows.iter().step_by(60) {
        let g = |s| Timeline::value(r, None, s).unwrap_or(0.0);
        println!("{:.0} gdp {:.0} clean {:.2} launch ${:.0}/kg implants {:.4} warm {:.2} life {:.1} un {:.3} techs {:.1}", r.year, g(S::GdpPerHead), g(S::CleanShare), g(S::LaunchCost), g(S::Implants), g(S::Warming), g(S::LifeExpectancy), g(S::Unemployment), g(S::Techs));
    }
    println!("{:?}", t.world.frontier);
    for e in t
        .branch()
        .events
        .iter()
        .filter(|e| e.text.contains("discovered"))
    {
        println!("{:.0} {} {}", e.year, e.nation, e.text);
    }
}
