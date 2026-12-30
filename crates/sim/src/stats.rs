//! Statistics recorded every step for each nation and for the world.

use crate::economy::{modernity, PARTICIPATION};
use crate::policy::P;
use crate::types::good::*;
use crate::types::*;

macro_rules! stats {
    ($($id:ident, $name:expr, $fmt:expr, $sum:expr;)*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        #[repr(usize)]
        pub enum S { $($id),* }
        pub const ALL: &[S] = &[$(S::$id),*];
        pub const NS: usize = ALL.len();
        impl S {
            /// Whether only a nation with its own states and cities has this value.
            pub fn local(self) -> bool { self as usize >= S::Rent as usize }
            pub fn name(self) -> &'static str { [$($name),*][self as usize] }
            pub fn fmt(self) -> Fmt { [$($fmt),*][self as usize] }
            /// Whether the world value is a sum. Otherwise it is a population-weighted mean.
            pub fn sums(self) -> bool { [$($sum),*][self as usize] }
        }
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fmt {
    Count,
    Money,
    Percent,
    Number,
}

stats! {
    Population, "Population", Fmt::Count, true;
    Gdp, "Real GDP", Fmt::Money, true;
    GdpPerHead, "Real GDP per person", Fmt::Money, false;
    RealWage, "Average real wage", Fmt::Money, false;
    LaborerWage, "Laborer real wage", Fmt::Money, false;
    OfficeWage, "Clerical real wage", Fmt::Money, false;
    Unemployment, "Unemployment", Fmt::Percent, false;
    OfficeUnemployment, "Clerical and professional unemployment", Fmt::Percent, false;
    Gini, "Income inequality (Gini)", Fmt::Number, false;
    LaborShare, "Labor share of GDP", Fmt::Percent, false;
    LivingBottom, "Laborer living standard (1 = subsistence)", Fmt::Number, false;
    Inflation, "Inflation", Fmt::Percent, false;
    InterestRate, "Interest rate", Fmt::Percent, false;
    DebtRatio, "Public debt to GDP", Fmt::Percent, false;
    TaxShare, "Government receipts to GDP", Fmt::Percent, false;
    CreditRatio, "Bank loans to GDP", Fmt::Percent, false;
    HomeDebt, "Household debt to GDP", Fmt::Percent, false;
    HousePrice, "House prices to income (1 = normal)", Fmt::Number, false;
    Confidence, "Confidence (1 = normal)", Fmt::Number, false;
    MoneyStock, "Money to GDP", Fmt::Percent, false;
    Deficit, "Budget deficit to GDP", Fmt::Percent, false;
    PriceLevel, "Price level", Fmt::Number, false;
    TradeShare, "Trade to GDP", Fmt::Percent, false;
    Investment, "Investment to GDP", Fmt::Percent, false;
    FarmShare, "Share of workers on farms", Fmt::Percent, false;
    IndustryShare, "Industry share of GDP", Fmt::Percent, false;
    ServiceShare, "Service share of GDP", Fmt::Percent, false;
    ComputeShare, "Compute share of GDP", Fmt::Percent, false;
    Literacy, "Literacy", Fmt::Percent, false;
    LifeExpectancy, "Life expectancy", Fmt::Number, false;
    Unrest, "Unrest", Fmt::Percent, false;
    Food, "Food per person (1 = enough)", Fmt::Number, false;
    Techs, "Technologies", Fmt::Number, false;
    AiOffice, "Office tasks done by AI", Fmt::Percent, false;
    AiPhysical, "Physical tasks done by robots", Fmt::Percent, false;
    PublicOwnership, "Equity owned by public fund", Fmt::Percent, false;
    Soldiers, "Soldiers", Fmt::Count, true;
    Firms, "Firms", Fmt::Count, true;
    Concentration, "Output of 10 largest firms", Fmt::Percent, false;
    CleanShare, "Energy from sun and wind", Fmt::Percent, false;
    LaunchCost, "Launch cost ($/kg)", Fmt::Number, false;
    Implants, "People with brain implants", Fmt::Percent, false;
    Warming, "Global warming (C)", Fmt::Number, false;
    Regions, "Regions", Fmt::Count, true;
    Enslaved, "People in slavery", Fmt::Percent, false;
    Colonized, "People in colonies", Fmt::Percent, false;
    Rent, "Real rent (2025 = 1)", Fmt::Number, false;
    HomeCost, "Real house price (2025 = 1)", Fmt::Number, false;
    HomesBuilt, "Homes started per existing home", Fmt::Percent, false;
    HomeShortage, "Missing homes", Fmt::Percent, false;
    Elderly, "People over 65", Fmt::Percent, false;
    PensionFund, "Social Security fund to GDP", Fmt::Percent, false;
    Interest, "Interest on public debt to GDP", Fmt::Percent, false;
    PowerPrice, "Real power price (2025 = 1)", Fmt::Number, false;
    PowerDemand, "Electricity use (TWh)", Fmt::Number, false;
    NuclearPower, "Nuclear share of power", Fmt::Percent, false;
    CleanPower, "Wind and solar share of power", Fmt::Percent, false;
    AirDeaths, "Deaths from power plants per year", Fmt::Number, false;
    RuleLives, "Lives saved by rule changes per year", Fmt::Number, false;
    FirmAid, "Aid to firms to GDP", Fmt::Percent, false;
    DataCenters, "Data center share of power", Fmt::Percent, false;
    AiAccident, "Odds of a large AI accident per year", Fmt::Percent, false;
    Unpaid, "Planned spending the state cannot pay", Fmt::Percent, false;
    StateSavings, "State savings to yearly spending", Fmt::Percent, false;
    StateCuts, "State spending cuts to GDP", Fmt::Percent, false;
    StateTaxes, "State tax rises to GDP", Fmt::Percent, false;
    StateDebt, "State and city debt to GDP", Fmt::Percent, false;
    Approval, "Approval of the president", Fmt::Percent, false;
    House, "House seats held by Democrats", Fmt::Percent, false;
    Senate, "Senate seats held by Democrats", Fmt::Percent, false;
    Fertility, "Children per woman", Fmt::Number, false;
    Young, "People under 20", Fmt::Percent, false;
    StudentDebt, "Student loans to GDP", Fmt::Percent, false;
    WomenPay, "Pay of women to men", Fmt::Percent, false;
    BlackPay, "Pay of Black to white workers", Fmt::Percent, false;
    HispanicPay, "Pay of Hispanic to white workers", Fmt::Percent, false;
    BlackJobless, "Black unemployment", Fmt::Percent, false;
    HispanicJobless, "Hispanic unemployment", Fmt::Percent, false;
    Uninsured, "People without health insurance", Fmt::Percent, false;
    HealthSpending, "All health spending to GDP", Fmt::Percent, false;
    Premium, "Health premium to pay (2025 = 1)", Fmt::Number, false;
    HospitalMargin, "Hospital profit margin", Fmt::Percent, false;
    TariffRate, "Average import tariff", Fmt::Percent, false;
    ChinaImports, "Imports that come from China", Fmt::Percent, false;
    ExportsLost, "Exports lost to foreign tariffs", Fmt::Percent, false;
}

/// Turns model units into rough 2011 dollars. Bare subsistence is a little over $500 a year.
pub const DOLLARS: f64 = 1500.0;

pub fn measure(n: &Nation, regs: &[Region], warming: f64, launch_cost: f64) -> Vec<f32> {
    let mut v = vec![0.0f32; NS];
    let people: f64 = regs.iter().map(Region::people).sum::<f64>().max(1.0);
    let mut set = |s: S, x: f64| v[s as usize] = if x.is_finite() { x as f32 } else { 0.0 };
    let f = &n.flows;
    let gdp = f.gdp.max(1e-9);
    let real = f.real_gdp * DOLLARS;
    let sum = |g: &dyn Fn(&Region) -> f64| regs.iter().map(g).sum::<f64>();
    let mean = |g: &dyn Fn(&Region) -> f64| sum(&|r| g(r) * r.people()) / people;
    let labor = sum(&|r| r.labor.iter().sum()).max(1.0);
    let employed = sum(&|r| r.employed.iter().sum()).max(1.0);
    set(S::Population, people);
    set(S::Gdp, real);
    set(S::GdpPerHead, real / people);
    let wage = |c: std::ops::Range<usize>| {
        let e = sum(&|r| r.employed[c.clone()].iter().sum()).max(1e-6);
        sum(&|r| c.clone().map(|k| r.employed[k] * r.wage[k]).sum()) / e / n.price_index * DOLLARS
    };
    set(S::RealWage, wage(0..4));
    set(S::LaborerWage, wage(0..1));
    set(S::OfficeWage, wage(2..3));
    set(S::Unemployment, f.jobless / labor);
    let office = sum(&|r| r.labor[2] + r.labor[3]);
    let office_idle = office - sum(&|r| r.employed[2] + r.employed[3]);
    let any = labor - employed;
    // Idle people who live off the land do not count as unemployed.
    let landless = (f.jobless / any.max(1.0)).min(1.0);
    set(
        S::OfficeUnemployment,
        office_idle / office.max(1.0) * landless,
    );
    set(
        S::Gini,
        gini(regs, modernity(n.tech) * (1.0 - n.p(P::Unions))),
    );
    set(S::LaborShare, f.wages / gdp);
    let low = sum(&|r| r.pop[0].n).max(1.0);
    set(
        S::LivingBottom,
        sum(&|r| r.pop[0].living * r.pop[0].n) / low,
    );
    set(S::Inflation, n.inflation);
    set(S::InterestRate, n.policy_rate);
    set(S::DebtRatio, n.debt() / gdp);
    set(S::TaxShare, f.revenue / gdp);
    set(
        S::CreditRatio,
        (n.banks.iter().map(|b| b.loans).sum::<f64>() + n.home_debt.iter().sum::<f64>()) / gdp,
    );
    set(S::HomeDebt, n.home_debt.iter().sum::<f64>() / gdp);
    set(S::HousePrice, n.house_price);
    set(S::Confidence, n.mood);
    set(S::MoneyStock, n.money_issued_with(n.tally.loans) / gdp);
    set(S::Deficit, (f.spending - f.revenue) / gdp);
    set(S::PriceLevel, n.price_index);
    set(S::TradeShare, (f.exports + f.imports) / gdp);
    set(S::Investment, (f.investment + f.building) / gdp);
    let farm = sum(&|r| r.sector_labor[FOOD]) + (any - f.jobless).max(0.0);
    set(S::FarmShare, (farm / labor).min(1.0));
    set(
        S::IndustryShare,
        (WOOD..=MACHINE).map(|g| f.sector[g]).sum::<f64>() / gdp,
    );
    set(S::ServiceShare, (f.sector[SERVICE] + f.sector[KNOW]) / gdp);
    set(S::ComputeShare, f.sector[COMPUTE] / gdp);
    set(S::Literacy, mean(&|r| r.literacy));
    // About one over the death rate, corrected for how young growing populations are.
    set(S::LifeExpectancy, 1.0 / (f.deaths + 0.0045).max(0.010));
    set(S::Unrest, mean(&|r| r.unrest));
    set(
        S::Food,
        sum(&|r| r.pop.iter().map(|p| p.food * p.n).sum()) / people,
    );
    set(S::Techs, n.tech.count_ones() as f64 + n.frontier);
    let tasks = |c: usize| {
        let w: f64 = f.sector.iter().sum::<f64>().max(1e-9);
        (0..NG)
            .map(|s| n.automation[s][c] * f.sector[s])
            .sum::<f64>()
            / w
    };
    set(S::AiOffice, 0.5 * (tasks(2) + tasks(3)));
    set(S::AiPhysical, 0.5 * (tasks(0) + tasks(1)));
    let held = sum(&|r| r.pop.iter().map(|p| p.equity).sum());
    set(
        S::PublicOwnership,
        n.fund_equity / (held + n.fund_equity).max(1e-9),
    );
    set(S::Soldiers, n.soldiers);
    set(S::Firms, n.firms.len() as f64);
    let made: f64 = (0..NG).map(|g| n.tally.output[g] * n.price[g]).sum();
    set(S::Concentration, n.tally.top.sum() / (made + 1e-9));
    set(S::CleanShare, n.clean);
    set(S::LaunchCost, launch_cost);
    let wired = |c: usize| sum(&|r| r.pop[c].n) * n.implants[c];
    set(S::Implants, (0..NC).map(wired).sum::<f64>() / people);
    set(S::Warming, warming);
    set(S::Regions, regs.len() as f64);
    set(S::Enslaved, sum(&|r| r.enslaved * r.pop[0].n) / people);
    set(S::Colonized, mean(&|r| r.colony as u8 as f64));
    if let Some(l) = &n.local {
        let p = &l.power;
        set(S::Rent, l.rent);
        set(S::HomeCost, l.price);
        set(S::HomesBuilt, l.building);
        set(S::HomeShortage, l.shortage);
        set(S::Elderly, l.old);
        set(S::PensionFund, l.fund);
        set(
            S::Interest,
            l.debt_rate * (n.debt() - n.debt_central.max(0.0)) / gdp,
        );
        set(S::PowerPrice, p.price);
        set(S::PowerDemand, p.demand);
        set(S::NuclearPower, p.nuclear / p.demand);
        set(S::CleanPower, p.clean / p.demand);
        set(S::AirDeaths, l.air_deaths);
        // Sized for the real United States, like deaths from power plants.
        set(S::RuleLives, -n.rule_deaths() * 342e6);
        set(S::FirmAid, n.sector_aid().iter().sum());
        set(S::DataCenters, p.data_centers / p.demand);
        set(S::AiAccident, l.ai_odds);
        set(S::Unpaid, (1.0 - f.spending / f.wanted.max(1e-6)).max(0.0));
        set(S::StateSavings, l.states.saved(l));
        set(S::StateCuts, l.states.cut);
        set(S::StateTaxes, l.states.raised + n.p(P::StateTax));
        set(S::StateDebt, l.states.debt(l));
        set(S::Approval, l.politics.approval);
        set(S::House, l.politics.house);
        set(S::Senate, l.politics.senate);
        let c = &l.cohorts;
        set(S::LifeExpectancy, c.life(n.long_life));
        set(S::Fertility, c.fertility);
        set(S::Young, c.young());
        set(S::StudentDebt, c.student_debt);
        set(S::WomenPay, c.pay[1]);
        set(S::BlackPay, c.pay[3]);
        set(S::HispanicPay, c.pay[4]);
        set(S::BlackJobless, c.jobless[3]);
        set(S::HispanicJobless, c.jobless[4]);
        set(S::Uninsured, l.health.cover.none);
        set(S::HealthSpending, l.health.spending);
        set(S::Premium, l.health.premium);
        set(S::HospitalMargin, l.health.margin);
        set(S::TariffRate, n.tariff());
        set(S::ChinaImports, l.partners.imports[0]);
        set(S::ExportsLost, l.partners.lost());
    }
    v
}

/// Gini over all groups, with log-normal spread inside each group.
fn gini(regs: &[Region], wide: f64) -> f64 {
    // Pay within a trade spreads out as work gets more varied and unions fade. Three points stand in
    // for the distribution within the group.
    let points = |s: f64| {
        [(-1.22f64, 0.3), (0.0, 0.4), (1.22, 0.3)].map(|(k, w)| ((k * s - s * s * 0.5).exp(), w))
    };
    let (workers, owners) = (points(0.38 + 0.32 * wide), points(0.75 + 0.35 * wide));
    // People go into narrow income brackets, each 5% above the last. That is much faster than
    // sorting, and the spread within a bracket hardly counts.
    const BRACKETS: usize = 400;
    let mut heads = [0.0f64; BRACKETS];
    let mut earned = [0.0f64; BRACKETS];
    for r in regs {
        for (c, p) in r.pop.iter().enumerate() {
            for (x, w) in if c == 4 { owners } else { workers } {
                let (y, n) = (p.living.max(0.02) * x, p.n * w);
                let at = (((y / 1e-3).ln() * 20.0) as usize).min(BRACKETS - 1);
                heads[at] += n;
                earned[at] += y * n;
            }
        }
    }
    let people: f64 = heads.iter().sum::<f64>().max(1.0);
    let income: f64 = earned.iter().sum::<f64>().max(1e-9);
    let (mut below, mut area) = (0.0, 0.0);
    for (n, y) in heads.iter().zip(earned) {
        let part = y / income;
        area += (n / people) * (2.0 * below + part);
        below += part;
    }
    (1.0 - area).clamp(0.0, 1.0)
}

/// World figures built from national ones.
pub fn world(nations: &[Nation]) -> Vec<f32> {
    let mut v = vec![0.0f32; NS];
    let alive: Vec<&Nation> = nations
        .iter()
        .filter(|n| n.alive && !n.stats.is_empty())
        .collect();
    let people: f64 = alive
        .iter()
        .map(|n| n.stats[S::Population as usize] as f64)
        .sum();
    for &s in ALL {
        let i = s as usize;
        v[i] = if s.sums() {
            alive.iter().map(|n| n.stats[i]).sum()
        } else {
            (alive
                .iter()
                .map(|n| n.stats[i] as f64 * n.stats[S::Population as usize] as f64)
                .sum::<f64>()
                / people.max(1.0)) as f32
        };
    }
    v
}

/// People available for work.
pub fn workforce(r: &Region) -> f64 {
    r.people() * PARTICIPATION
}
