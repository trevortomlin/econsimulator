//! Ready-made policy sets: whole economic models, and "what if" changes to real history.

use crate::history::History;
use crate::policy::P;
use crate::timeline::{Choice, Timeline};

/// A named set of policies.
pub struct Model {
    pub name: &'static str,
    pub note: &'static str,
    pub set: &'static [(P, f64)],
}

/// Whole ways to run an economy, from no state at all to full planning.
pub const MODELS: &[Model] = &[
    Model {
        name: "Laissez-faire",
        note: "Gold money, no central bank, almost no rules, welfare or unions.",
        set: &[
            (P::GoldStandard, 1.0),
            (P::CentralBank, 0.0),
            (P::DepositInsurance, 0.0),
            (P::Bailouts, 0.0),
            (P::Qe, 0.0),
            (P::Regulation, 0.0),
            (P::Unions, 0.0),
            (P::MinWage, 0.0),
            (P::Unemployment, 0.0),
            (P::Stimulus, 0.0),
            (P::Deficit, 0.0),
            (P::Health, 0.005),
            (P::Education, 0.015),
            (P::Antitrust, 0.0),
            (P::StateOwnership, 0.0),
        ],
    },
    Model {
        name: "No central bank",
        note: "Paper money that grows by a fixed rule. Nobody sets rates or rescues banks.",
        set: &[
            (P::GoldStandard, 0.0),
            (P::CentralBank, 0.0),
            (P::Bailouts, 0.0),
            (P::Qe, 0.0),
        ],
    },
    Model {
        name: "Gold standard",
        note: "Money tied to metal, with a central bank that must defend it.",
        set: &[(P::GoldStandard, 1.0), (P::Qe, 0.0)],
    },
    Model {
        name: "Few rules",
        note: "No business regulation, antitrust, unions or minimum wage.",
        set: &[
            (P::Regulation, 0.0),
            (P::Antitrust, 0.0),
            (P::Unions, 0.0),
            (P::MinWage, 0.0),
        ],
    },
    Model {
        name: "Nordic",
        note: "Strong unions, large public services, generous benefits, open trade.",
        set: &[
            (P::Unions, 0.8),
            (P::Regulation, 0.5),
            (P::Unemployment, 0.6),
            (P::Health, 0.09),
            (P::Education, 0.07),
            (P::Retraining, 0.01),
            (P::Openness, 1.0),
            (P::NegativeTax, 0.25),
            (P::StateOwnership, 0.1),
            (P::Deficit, 0.0),
        ],
    },
    Model {
        name: "State planning",
        note: "The state owns most firms, fixes prices and closes trade.",
        set: &[
            (P::StateOwnership, 0.95),
            (P::PriceControls, 0.8),
            (P::Openness, 0.15),
            (P::Military, 0.12),
            (P::Infrastructure, 0.10),
            (P::Unemployment, 0.3),
            (P::JobGuarantee, 0.9),
            (P::Unions, 0.0),
        ],
    },
    Model {
        name: "Green push",
        note: "High carbon tax and large support for clean energy.",
        set: &[(P::CarbonTax, 0.8), (P::GreenSubsidy, 0.015)],
    },
    Model {
        name: "Space race",
        note: "3% of GDP for space, about four times the Apollo peak.",
        set: &[(P::SpaceProgram, 0.03)],
    },
];

/// A change of law in America today. `set` gives new levels, `add` changes what is there.
pub struct Reform {
    pub level: &'static str,
    pub name: &'static str,
    pub note: &'static str,
    pub set: &'static [(P, f64)],
    pub add: &'static [(P, f64)],
}

const fn reform(
    level: &'static str,
    name: &'static str,
    note: &'static str,
    set: &'static [(P, f64)],
    add: &'static [(P, f64)],
) -> Reform {
    Reform {
        level,
        name,
        note,
        set,
        add,
    }
}

/// Year in which every reform starts.
pub const REFORM_YEAR: f64 = 2027.0;

#[rustfmt::skip]
pub const REFORMS: &[Reform] = &[
    reform("City", "Loosen zoning", "Cities drop most limits on what may be built.", &[(P::Zoning, 0.10)], &[]),
    reform("City", "Fast housing permits", "Permits in about two months.", &[(P::PermitTime, 0.15)], &[]),
    reform("City", "Stricter zoning", "Every city moves toward the rules of the strictest.", &[(P::Zoning, 0.60)], &[]),
    reform("City", "Rent control everywhere", "Rent caps on 80% of rentals.", &[(P::RentControl, 0.8)], &[]),
    reform("City", "Double property tax", "Yearly tax on homes goes from 1% to 2%.", &[(P::PropertyTax, 0.02)], &[]),
    reform("City", "No quota or fees on new homes", "Cities drop impact fees and quotas of cheap homes.", &[(P::ImpactFees, 0.0), (P::AffordableQuota, 0.0)], &[]),
    reform("City", "Factory homes and conversions", "Homes built in factories and offices turned into homes are allowed everywhere.", &[(P::FactoryHomes, 1.0), (P::OfficeHomes, 1.0)], &[]),
    reform("City", "Tenant protection package", "Slow evictions, limits on short rentals and on corporate landlords.", &[(P::EvictionRules, 0.9), (P::ShortRentals, 0.8), (P::LandlordLimits, 0.8)], &[]),
    reform("City", "Tax land instead of buildings", "Property tax moves from buildings to land.", &[(P::LandValueTax, 1.0)], &[]),
    reform("City", "Half as many police", "Police budgets are cut in half.", &[(P::Police, 0.00235)], &[]),
    reform("State", "States override zoning", "States forbid most local limits on homes.", &[(P::Preemption, 0.85)], &[]),
    reform("State", "Fewer job licenses", "Licensed share falls to the level of the 1970s, and non-compete contracts end.", &[(P::Licensing, 0.10), (P::NonCompetes, 0.0)], &[]),
    reform("State", "Child benefits and care", "Another 1% of GDP for parents and childcare.", &[(P::Childcare, 0.014)], &[]),
    reform("State", "Ban local solar and wind bans", "Large solar and wind farms allowed everywhere.", &[(P::SolarBans, 0.0)], &[]),
    reform("State", "States block clean power", "Moratoria on reactors spread, and most counties ban solar and wind farms.", &[(P::SolarBans, 0.7), (P::NuclearBan, 0.8), (P::CleanStandard, 0.0)], &[]),
    reform("State", "Fewer people in prison", "The number of prisoners falls by 40%, and drug laws are eased.", &[(P::Prisons, 330.0), (P::DrugLaws, 0.8)], &[]),
    reform("State", "Right to work everywhere", "No worker has to pay union dues.", &[(P::RightToWork, 1.0)], &[]),
    reform("State", "No subsidies for single firms", "States and cities stop giving tax breaks to single companies.", &[(P::LocalDeals, 0.0), (P::DataCenterBreaks, 0.0)], &[]),
    reform("Federal", "Fast nuclear licensing", "Light rules, no state bans, short reviews.", &[(P::NuclearRules, 0.2), (P::NuclearBan, 0.0), (P::Review, 1.0)], &[]),
    reform("Federal", "Nuclear build-out", "Fast licensing plus 0.7% of GDP a year in support for clean power.", &[(P::NuclearRules, 0.2), (P::NuclearBan, 0.0), (P::Review, 1.0), (P::GreenSubsidy, 0.008)], &[]),
    reform("Federal", "Shorter reviews", "Environmental reviews take eight months.", &[(P::Review, 0.7)], &[]),
    reform("Federal", "Carbon tax", "About $20 per MWh on gas power and twice that on coal.", &[(P::CarbonTax, 0.45)], &[]),
    reform("Federal", "More immigration", "3 million net arrivals a year.", &[(P::Migrants, 0.0086)], &[]),
    reform("Federal", "Zero net migration", "As many leave as come.", &[(P::Migrants, 0.0)], &[]),
    reform("Federal", "Pension cut by law", "Benefits fall by a quarter when the fund is empty.", &[(P::PensionCut, 1.0)], &[]),
    reform("Federal", "Tax rise", "Income tax goes up by 5 points.", &[], &[(P::IncomeTax, 0.05)]),
    reform("Federal", "Tax cut", "Income tax goes down by 3 points.", &[], &[(P::IncomeTax, -0.03)]),
    reform("Federal", "Double public research", "Research goes from 0.7% to 1.4% of GDP.", &[(P::Research, 0.014)], &[]),
    reform("Federal", "Halve public research", "Research falls to 0.35% of GDP.", &[(P::Research, 0.0035)], &[]),
    reform("Federal", "20% tariffs", "Collected rate goes to 20%.", &[(P::Tariff, 0.20)], &[]),
    reform("Federal", "Lift the payroll tax cap", "Social Security tax applies to all pay.", &[(P::PayrollCap, 1.0)], &[]),
    reform("Federal", "Retire at 70", "The full pension age goes from 67 to 70.", &[(P::RetirementAge, 70.0)], &[]),
    reform("Federal", "Save Social Security", "Taxes on all pay, one more point of payroll tax, retirement at 68 and slower growth of pensions.", &[(P::PayrollCap, 1.0), (P::PayrollTax, 0.134), (P::RetirementAge, 68.0), (P::PensionGrowth, 0.3)], &[]),
    reform("Federal", "Tax the rich", "Ten more points on top incomes, a 60% estate tax, 2% on wealth, and taxes on trades and buybacks.", &[(P::TopTax, 0.1), (P::DividendTax, 0.05), (P::EstateTax, 0.6), (P::WealthTax, 0.02), (P::TradeTax, 0.001), (P::BuybackTax, 0.04)], &[]),
    reform("Federal", "Public health insurance", "The state takes over private premiums, paid with borrowed money.", &[(P::PublicInsurance, 1.0)], &[]),
    reform("Federal", "Lower drug and hospital costs", "State-set drug prices, more doctors, nurses who treat alone, no hospital permits.", &[(P::DrugPrices, 0.8), (P::DoctorSlots, 1.5), (P::NurseRights, 1.0), (P::HospitalPermits, 0.0)], &[]),
    reform("Federal", "Larger safety net", "Food stamps, the earned income credit and rent vouchers all double.", &[(P::FoodStamps, 0.0066), (P::WorkBonus, 0.0042), (P::RentAid, 0.0036)], &[]),
    reform("Federal", "Smaller safety net", "Food stamps, vouchers and insurance subsidies are cut in half, with strict work tests.", &[(P::FoodStamps, 0.00165), (P::RentAid, 0.0009), (P::InsuranceAid, 0.0015), (P::WorkTests, 1.0)], &[]),
    reform("Federal", "Pollution rules repealed", "No limits on carbon, methane or cars, and weak air rules.", &[(P::PlantCarbon, 0.0), (P::MethaneRules, 0.0), (P::CarRules, 0.0), (P::AirRules, 0.2)], &[]),
    reform("Federal", "Strict pollution rules", "Tight limits on power plants, cars, methane and dirty air.", &[(P::PlantCarbon, 0.9), (P::MethaneRules, 0.9), (P::CarRules, 0.8), (P::AirRules, 0.9)], &[]),
    reform("Federal", "Loose banking rules", "No stress tests, easy mortgages, no rules for private credit.", &[(P::StressTests, 0.0), (P::LoanLimits, 0.1), (P::ShadowRules, 0.0), (P::BankCapital, 0.06)], &[]),
    reform("Federal", "Strict banking rules", "Hard stress tests, mortgage limits and rules for private credit.", &[(P::StressTests, 1.0), (P::LoanLimits, 0.9), (P::ShadowRules, 0.9), (P::BankCapital, 0.14)], &[]),
    reform("Federal", "A president runs the Fed", "The Fed follows the wishes of the White House.", &[(P::FedPressure, 1.0)], &[]),
    reform("Federal", "Mass deportation", "One million people a year are removed.", &[(P::Deportations, 0.003)], &[]),
    reform("Federal", "Many more skilled visas", "Two million arrivals a year, 70% of them skilled.", &[(P::SkilledVisas, 0.7), (P::Migrants, 0.0057)], &[]),
    reform("Subsidies", "No subsidies for firms", "Every subsidy for farms, factories, chips, energy, exports and data centers ends.", &[(P::FarmAid, 0.0), (P::ChipAid, 0.0), (P::FactoryAid, 0.0), (P::FossilAid, 0.0), (P::NuclearAid, 0.0), (P::ExportAid, 0.0), (P::LocalDeals, 0.0), (P::DataCenterBreaks, 0.0), (P::SmallFirmAid, 0.0), (P::GreenSubsidy, 0.0), (P::EthanolRule, 0.0)], &[]),
    reform("Subsidies", "Industrial policy", "1.5% of GDP a year for factories, chips and clean energy.", &[(P::FactoryAid, 0.007), (P::ChipAid, 0.004), (P::GreenSubsidy, 0.004)], &[]),
    reform("Subsidies", "Triple farm aid", "Farm payments go to 0.4% of GDP.", &[(P::FarmAid, 0.004)], &[]),
    reform("Subsidies", "No farm aid or ethanol rule", "Farmers get no payments and fuel needs no ethanol.", &[(P::FarmAid, 0.0), (P::EthanolRule, 0.0)], &[]),
    reform("Subsidies", "Public home building", "1% of GDP a year for new homes.", &[(P::PublicHomes, 0.01)], &[]),
    reform("Subsidies", "Help for home buyers", "0.4% of GDP a year for down payments.", &[(P::BuyerAid, 0.004)], &[]),
    reform("Subsidies", "Clean energy push", "0.5% of GDP for solar, wind, reactors and electric cars, and no tariffs on panels.", &[(P::GreenSubsidy, 0.003), (P::NuclearAid, 0.001), (P::CarAid, 0.001), (P::SolarTariffs, 0.0), (P::GridSiting, 0.9)], &[]),
    reform("Subsidies", "Fossil fuel push", "Bigger tax breaks, open federal land and no support for clean power.", &[(P::FossilAid, 0.0015), (P::Drilling, 1.0), (P::GreenSubsidy, 0.0), (P::SolarTariffs, 1.5), (P::CleanStandard, 0.0)], &[]),
    reform("Subsidies", "More schooling and training", "1% of GDP a year more for skills.", &[(P::PreK, 0.005), (P::CollegeAid, 0.0055), (P::Apprentices, 0.002)], &[]),
    reform("AI rules", "No AI rules", "One federal law wipes out state rules, and nothing replaces them.", &[(P::AiTesting, 0.0), (P::AiLiability, 0.0), (P::AiDecisions, 0.0), (P::HumanSignoff, 0.0), (P::AiPatchwork, 0.0), (P::AiCopyright, 0.0), (P::AiLabels, 0.0), (P::Privacy, 0.0), (P::DataCenterLimits, 0.0), (P::OpenModels, 1.0), (P::SelfDriving, 1.0)], &[]),
    reform("AI rules", "European AI rules", "Tests, labels, privacy, limits on automated decisions and liability, in one national law.", &[(P::AiTesting, 0.8), (P::AiLiability, 0.7), (P::AiDecisions, 0.8), (P::HumanSignoff, 0.7), (P::AiPatchwork, 0.0), (P::AiCopyright, 0.6), (P::AiLabels, 0.9), (P::Privacy, 0.9), (P::OpenModels, 0.7)], &[]),
    reform("AI rules", "Fifty different AI laws", "States go their own way, and many limit AI decisions and data centers.", &[(P::AiPatchwork, 1.0), (P::AiDecisions, 0.6), (P::HumanSignoff, 0.6), (P::DataCenterLimits, 0.4)], &[]),
    reform("AI rules", "Safety first", "Tests before release, a cap on training size and public safety research.", &[(P::AiTesting, 1.0), (P::ComputeLimit, 0.4), (P::AiLiability, 0.8), (P::AiSafetyMoney, 0.002), (P::OpenModels, 0.4)], &[]),
    reform("AI rules", "Pause large AI", "No training runs above today's size.", &[(P::ComputeLimit, 1.0), (P::AiTesting, 1.0)], &[]),
    reform("AI rules", "A human must sign off", "AI may help but not decide in medicine, law, schools and offices.", &[(P::HumanSignoff, 1.0), (P::AiDecisions, 0.8)], &[]),
    reform("AI rules", "AI race", "Tax breaks for data centers, public AI computers, no limits on sites, fast adoption by the state.", &[(P::DataCenterBreaks, 0.0015), (P::PublicCompute, 0.003), (P::DataCenterLimits, 0.0), (P::AiInGovernment, 1.0), (P::AiTesting, 0.0), (P::SelfDriving, 1.0)], &[]),
    reform("AI rules", "Stop new data centers", "Pauses on new sites spread to most of the country, and tax breaks end.", &[(P::DataCenterLimits, 0.9), (P::DataCenterBreaks, 0.0)], &[]),
    reform("AI rules", "Split up AI giants", "Chips, clouds and models may not belong to one firm. Models are open.", &[(P::AiAntitrust, 1.0), (P::OpenModels, 1.0), (P::Antitrust, 0.8)], &[]),
    reform("AI rules", "Cushion for workers", "Wage insurance, six months of notice, retraining and longer benefits.", &[(P::WageInsurance, 1.0), (P::LayoffNotice, 6.0), (P::Retraining, 0.004), (P::BenefitWeeks, 52.0)], &[]),
    reform("All", "Build more", "Loose zoning, fast permits, fast nuclear, short reviews, fewer licenses, more research and 2 million arrivals.", &[(P::Zoning, 0.10), (P::PermitTime, 0.15), (P::Preemption, 0.85), (P::SolarBans, 0.05), (P::NuclearRules, 0.2), (P::NuclearBan, 0.0), (P::Review, 0.7), (P::Licensing, 0.10), (P::NonCompetes, 0.0), (P::Research, 0.014), (P::Migrants, 0.0057)], &[]),
    reform("All", "Block more", "Strict zoning, slow permits, long reviews, bans on new plants, more licenses and no net migration.", &[(P::Zoning, 0.60), (P::PermitTime, 1.5), (P::Preemption, 0.0), (P::SolarBans, 0.6), (P::NuclearRules, 1.0), (P::NuclearBan, 0.8), (P::Review, 4.5), (P::Licensing, 0.35), (P::NonCompetes, 1.0), (P::Migrants, 0.0)], &[]),
    reform("State", "States may borrow in slumps", "Balanced budget rules end.", &[(P::BalancedBudgets, 0.0)], &[]),
    reform("State", "Rainy day funds twice as large", "States save a quarter of a yearly budget.", &[(P::RainyFunds, 0.25)], &[]),
    reform("State", "Higher state minimum wages", "State minimum wages rise by half.", &[(P::StateMinWage, 1.5)], &[]),
    reform("City", "No parking rules and one stair", "Builders decide on parking, and small buildings need one stair.", &[(P::ParkingRules, 0.0), (P::OneStair, 1.0)], &[]),
    reform("City", "Tolls on crowded streets everywhere", "Every large city charges drivers in the center.", &[(P::RoadTolls, 1.0)], &[]),
    reform("Federal", "A third less money for states", "Grants for Medicaid, schools and roads are cut.", &[(P::StateGrants, 0.025)], &[]),
    reform("Federal", "Medicare from age 55", "Ten more years of people get public insurance.", &[(P::MedicareAge, 55.0)], &[]),
    reform("Federal", "Caps on hospital prices and mergers", "Insurers pay close to what Medicare pays.", &[(P::HospitalPrices, 0.8), (P::HospitalMergers, 0.9)], &[]),
    reform("Federal", "60% more tariff on China", "On top of the tariffs that apply today.", &[(P::TariffChina, 0.6)], &[]),
    reform("Federal", "End the trade pact with Mexico and Canada", "Goods from both neighbors pay full duty.", &[(P::NorthTrade, 0.0)], &[]),
    reform("Federal", "Free trade with allies", "No extra tariff on Europe or Japan or the neighbors.", &[(P::TariffEu, -0.098), (P::TariffJapan, -0.135), (P::TariffMexico, -0.086), (P::TariffCanada, -0.085)], &[]),
    reform("Federal", "Triple the child tax credit", "Cash for families goes to 1.26% of GDP.", &[(P::ChildCredit, 0.0126)], &[]),
    reform("Federal", "Tax gains at death", "Heirs no longer escape tax on gains.", &[(P::DeathGains, 1.0)], &[]),
    reform("Federal", "End the tax breaks of 2025 on tips and overtime", "Deductions for tips and overtime and car loans and older people end.", &[(P::TipBreak, 0.0)], &[]),
    reform("Federal", "Public care for the old at home", "Public insurance pays for long-term care.", &[(P::LongCare, 1.0)], &[]),
    reform("Federal", "Homes for the homeless", "Five times as much money for shelter and homes.", &[(P::HomelessAid, 0.002)], &[]),
    reform("Federal", "Rules for AI agents and layoffs", "Owners answer for AI agents and must warn staff and report accidents.", &[(P::AgentRules, 0.9), (P::AiNotice, 0.9), (P::AiReports, 0.9)], &[]),
    reform("Federal", "Digital dollar for all", "Accounts at the central bank for everyone.", &[(P::DigitalDollar, 1.0)], &[]),
    reform("All", "Better schools", "Teachers earn 20% more and every child eats free.", &[(P::TeacherPay, 0.2), (P::SchoolMeals, 1.0)], &[]),
    reform("All", "Winners change the law", "The party in power moves taxes and trade and benefits its way.", &[(P::PartyAgenda, 1.0)], &[]),
    reform("All", "Winners change the law without a filibuster", "The same with 51 votes for every law.", &[(P::PartyAgenda, 1.0), (P::Filibuster, 0.0)], &[]),
];

impl Reform {
    /// Adds a branch where this reform becomes law in [`REFORM_YEAR`], and runs it to `until`.
    pub fn run(&self, t: &mut Timeline, until: f64) {
        branch(t, self.name, REFORM_YEAR, until, |t| self.enact(t));
    }

    /// Puts the reform into law at the present step.
    pub fn enact(&self, t: &mut Timeline) {
        apply(t, 0, self.set);
        for &(p, more) in self.add {
            let v = t.world.nations[0].p(p) + more;
            apply(t, 0, &[(p, v)]);
        }
    }
}

/// A change to what really happened, from one date on.
pub struct WhatIf {
    pub period: History,
    pub name: &'static str,
    pub note: &'static str,
    pub year: f64,
    pub set: &'static [(P, f64)],
}

pub const WHAT_IFS: &[WhatIf] = &[
    WhatIf {
        period: History::Gilded,
        name: "Fed from 1870",
        note: "A central bank and deposit insurance, still on gold.",
        year: 1870.5,
        set: &[
            (P::CentralBank, 0.8),
            (P::DepositInsurance, 0.9),
            (P::Bailouts, 0.6),
        ],
    },
    WhatIf {
        period: History::Gilded,
        name: "Modern rules and services",
        note: "Today's level of regulation, unions, schooling and health spending.",
        year: 1870.5,
        set: &[
            (P::Regulation, 0.4),
            (P::Unions, 0.4),
            (P::Education, 0.05),
            (P::Health, 0.05),
            (P::Unemployment, 0.25),
        ],
    },
    WhatIf {
        period: History::Depression,
        name: "No New Deal",
        note: "From 1933: no deficits, relief, deposit insurance or bank rescue, and gold stays.",
        year: 1933.0,
        set: &[
            (P::Deficit, 0.0),
            (P::Stimulus, 0.0),
            (P::DepositInsurance, 0.0),
            (P::Bailouts, 0.0),
            (P::GoldStandard, 1.0),
            (P::CentralBank, 0.3),
            (P::Unions, 0.1),
            (P::Regulation, 0.08),
            (P::MinWage, 0.0),
            (P::Unemployment, 0.0),
        ],
    },
    WhatIf {
        period: History::Depression,
        name: "New Deal in 1930",
        note: "The same measures three years earlier, off gold, with 5% deficits.",
        year: 1930.0,
        set: &[
            (P::Deficit, 0.05),
            (P::Stimulus, 0.04),
            (P::DepositInsurance, 0.95),
            (P::Bailouts, 0.6),
            (P::GoldStandard, 0.3),
            (P::CentralBank, 0.5),
        ],
    },
    WhatIf {
        period: History::Depression,
        name: "2008-style Fed in 1929",
        note: "Off gold, bank rescues, deposit insurance and bond buying from the crash on.",
        year: 1929.8,
        set: &[
            (P::CentralBank, 1.0),
            (P::GoldStandard, 0.0),
            (P::DepositInsurance, 0.95),
            (P::Bailouts, 0.9),
            (P::Qe, 0.05),
        ],
    },
    WhatIf {
        period: History::Depression,
        name: "Never leave gold",
        note: "Everything as it was, but the 1933 exit from gold never happens.",
        year: 1933.0,
        set: &[(P::GoldStandard, 1.0), (P::CentralBank, 0.3)],
    },
    WhatIf {
        period: History::Postwar,
        name: "No central bank",
        note: "From 1950, money grows by a fixed 3% rule.",
        year: 1950.0,
        set: &[
            (P::CentralBank, 0.0),
            (P::GoldStandard, 0.0),
            (P::Bailouts, 0.0),
        ],
    },
    WhatIf {
        period: History::Postwar,
        name: "Keep gold after 1971",
        note: "The dollar stays tied to gold.",
        year: 1971.0,
        set: &[(P::GoldStandard, 1.0)],
    },
    WhatIf {
        period: History::Postwar,
        name: "No Volcker",
        note: "The loose policy of the 1970s goes on.",
        year: 1979.5,
        set: &[(P::CentralBank, 0.5), (P::InflationTarget, 0.065)],
    },
    WhatIf {
        period: History::Recent,
        name: "No rescue in 2008",
        note: "No bank bailouts, stimulus or bond buying, and a balanced budget.",
        year: 2008.5,
        set: &[
            (P::Bailouts, 0.0),
            (P::Stimulus, 0.0),
            (P::Qe, 0.0),
            (P::Deficit, 0.0),
        ],
    },
    WhatIf {
        period: History::Recent,
        name: "Austerity from 2010",
        note: "The budget is balanced by 2010 and stays so.",
        year: 2010.0,
        set: &[(P::Deficit, 0.0), (P::Stimulus, 0.0)],
    },
    WhatIf {
        period: History::Recent,
        name: "Strict lending rules",
        note: "Double bank capital and firm regulation from 2000.",
        year: 2000.5,
        set: &[(P::Regulation, 0.6), (P::BankCapital, 0.14)],
    },
    WhatIf {
        period: History::Recent,
        name: "No COVID checks",
        note: "No stimulus checks, extra benefits or bond buying in 2020 and 2021.",
        year: 2020.0,
        set: &[(P::Checks, 0.0), (P::Unemployment, 0.25), (P::Qe, 0.0)],
    },
];

/// Sets policies in one nation at the present step.
pub fn apply(t: &mut Timeline, nation: u8, set: &[(P, f64)]) {
    for &(policy, v) in set {
        t.decide(Choice::Policy {
            nation,
            policy,
            value: Some(v),
        });
    }
}

/// Splits off the main line in `year`, makes a change there, and runs it to `until`.
fn branch(t: &mut Timeline, name: &str, year: f64, until: f64, change: impl FnOnce(&mut Timeline)) {
    t.switch(0);
    while t.world.year < year {
        t.advance();
    }
    t.seek(t.step_at_year(year));
    t.fork(name.into());
    change(t);
    while t.world.year < until - 1e-6 {
        t.advance();
    }
}

impl WhatIf {
    /// Last year to compare. War finance swamps everything after 1941.
    pub fn end(&self) -> f64 {
        match self.period {
            History::Depression => 1941.0,
            p => p.span().1,
        }
    }

    /// Adds a branch where this change is made, and runs it to `until`.
    pub fn run(&self, t: &mut Timeline, until: f64) {
        branch(t, self.name, self.year, until, |t| apply(t, 0, self.set));
    }
}
