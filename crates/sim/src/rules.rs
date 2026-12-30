//! Laws, programs and subsidies that act through one table.
//!
//! Each rule has a level in 2025 ([`Rule::now`]). Only a change from that level has an effect, so
//! the start itself is neutral. Programs that cost money are paid in full from the treasury, and
//! what they buy or who gets the cash is part of the table.
//!
//! In nations without states and cities of their own, programs start at nothing and rules start at
//! the American level of 2025, which leaves them without effect until somebody changes them.

use crate::policy::{NP, P, POLICIES};
use crate::types::good::*;
use crate::types::*;
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;
use Basis::*;
use Ch::*;
use Pays::*;

/// What a rule can act on. The first nine are productivity by sector, in the order of the goods.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Ch {
    Food,
    Wood,
    Metal,
    Energy,
    Goods,
    Machines,
    Services,
    Knowledge,
    Compute,
    Output,
    Workers,
    Invest,
    Entry,
    Markup,
    LowPay,
    UnionPower,
    BenefitReach,
    Births,
    Deaths,
    Reach,
    Levy,
    Fee,
    HealthBill,
    InfraCost,
    HomeCost,
    HomeSupply,
    HomeDemand,
    Rent,
    Credit,
    Crisis,
    PowerNeed,
    GasCost,
    CleanCost,
    NuclearCost,
    GridSpeed,
    CoalExit,
    DataCenters,
    PowerPrice,
    Disaster,
    Pandemic,
    ChipSafety,
    AiProgress,
    OfficeAi,
    Robots,
    OfficeAiLimit,
    AiOwners,
    AiRisk,
    AiCare,
    BondRate,
    InflationDrift,
}

/// How an effect reads in words, how large all rules together may push it, and whether it only
/// exists where a nation tracks its own states and cities.
struct Channel {
    name: &'static str,
    unit: Unit,
    least: f64,
    most: f64,
    local: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Unit {
    /// A share, shown as a percentage.
    Share,
    /// Thousands of people a year in a country of 342 million.
    Thousands,
    /// Dollars per MWh.
    Dollars,
}

const fn ch(name: &'static str, unit: Unit, least: f64, most: f64, local: bool) -> Channel {
    Channel {
        name,
        unit,
        least,
        most,
        local,
    }
}

pub const NCH: usize = 50;

#[rustfmt::skip]
const CHANNELS: [Channel; NCH] = [
    ch("farm output", Unit::Share, -0.3, 0.2, false),
    ch("wood output", Unit::Share, -0.3, 0.2, false),
    ch("metal output", Unit::Share, -0.3, 0.2, false),
    ch("energy output", Unit::Share, -0.3, 0.2, false),
    ch("factory output", Unit::Share, -0.3, 0.2, false),
    ch("machinery output", Unit::Share, -0.3, 0.2, false),
    ch("service output", Unit::Share, -0.3, 0.2, false),
    ch("knowledge work output", Unit::Share, -0.3, 0.2, false),
    ch("compute output", Unit::Share, -0.5, 0.3, false),
    ch("output in every sector", Unit::Share, -0.2, 0.1, false),
    ch("people at work", Unit::Share, -0.08, 0.08, false),
    ch("return that new investment must earn", Unit::Share, -0.02, 0.04, false),
    ch("new firms", Unit::Share, -1.0, 1.0, false),
    ch("profit margins", Unit::Share, -0.05, 0.05, false),
    ch("push on pay of ordinary workers", Unit::Share, -0.01, 0.02, false),
    ch("union power", Unit::Share, -0.3, 0.3, false),
    ch("reach of unemployment benefit", Unit::Share, -0.6, 1.0, false),
    ch("births", Unit::Share, -0.3, 0.3, false),
    ch("deaths a year", Unit::Thousands, -200.0, 300.0, false),
    ch("taxes that get collected", Unit::Share, -0.05, 0.03, false),
    ch("tax from the rich, share of GDP", Unit::Share, -0.02, 0.04, false),
    ch("tax from everyone, share of GDP", Unit::Share, -0.02, 0.04, false),
    ch("public health spending, share of GDP", Unit::Share, -0.02, 0.05, false),
    ch("cost of public works", Unit::Share, -0.3, 0.5, false),
    ch("cost of building homes", Unit::Share, -0.2, 0.3, true),
    ch("homes added a year", Unit::Share, -0.004, 0.006, true),
    ch("home prices", Unit::Share, -0.1, 0.1, true),
    ch("rents", Unit::Share, -0.05, 0.05, true),
    ch("household lending", Unit::Share, -0.5, 0.3, false),
    ch("odds of a financial crisis", Unit::Share, -1.5, 1.0, true),
    ch("electricity use", Unit::Share, -0.15, 0.15, true),
    ch("cost of gas power per MWh", Unit::Dollars, -15.0, 60.0, true),
    ch("cost of solar and wind per MWh", Unit::Dollars, -15.0, 20.0, true),
    ch("cost of new reactors per MWh", Unit::Dollars, -45.0, 20.0, true),
    ch("speed of grid building", Unit::Share, -0.5, 0.5, true),
    ch("coal plants closed a year", Unit::Share, -0.04, 0.15, true),
    ch("growth of data centers", Unit::Share, -1.5, 0.8, true),
    ch("power price", Unit::Share, -0.15, 0.15, true),
    ch("storm and fire losses", Unit::Share, -0.7, 0.5, true),
    ch("harm from a pandemic", Unit::Share, -0.7, 0.4, true),
    ch("harm from a war over Taiwan", Unit::Share, -0.5, 0.2, true),
    ch("speed of AI progress", Unit::Share, -2.5, 0.4, false),
    ch("speed of office AI adoption", Unit::Share, -1.5, 0.5, false),
    ch("speed of robot adoption", Unit::Share, -1.5, 0.5, false),
    ch("most office tasks AI may do", Unit::Share, -0.9, 0.3, false),
    ch("AI profits that go only to owners", Unit::Share, -0.5, 0.5, false),
    ch("odds of an AI accident", Unit::Share, -2.5, 1.0, true),
    ch("protection from AI errors and fraud", Unit::Share, -1.0, 1.5, false),
    ch("interest on public debt", Unit::Share, -0.005, 0.02, true),
    ch("drift of inflation above target", Unit::Share, -0.005, 0.02, false),
];

/// Where the size of an effect comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Basis {
    /// Scaled from a number in a study or official report that is listed in `docs/research`.
    Source,
    /// A guess at a plausible size.
    Judgment,
}

impl Basis {
    pub fn name(self) -> &'static str {
        match self {
            Source => "from a source",
            Judgment => "judgment",
        }
    }
}

pub struct Fx {
    pub on: Ch,
    /// Effect of raising the policy by 1.
    pub by: f64,
    pub basis: Basis,
}

const fn fx(on: Ch, by: f64, basis: Basis) -> Fx {
    Fx { on, by, basis }
}

/// Who receives the money of a program.
pub enum Pays {
    Nothing,
    /// Cash to people, with weights per person by class.
    Cash([f64; NC]),
    /// Public purchases, as shares by good.
    Buys(&'static [(usize, f64)]),
    /// Firms of one sector, in step with their sales.
    Sector(usize),
    /// Owners of firms.
    Owners,
    /// Shares bought for people outside the owner class.
    Shares,
}

pub struct Rule {
    pub p: P,
    /// Level in America in 2025.
    pub now: f64,
    /// Which level of government decides.
    pub who: &'static str,
    /// Years until most of the effect is felt.
    pub years: f64,
    pub pays: Pays,
    /// Share of GDP spent when the policy stands at 1.
    pub scale: f64,
    pub effects: &'static [Fx],
}

const fn rule(
    p: P,
    now: f64,
    who: &'static str,
    years: f64,
    pays: Pays,
    scale: f64,
    effects: &'static [Fx],
) -> Rule {
    Rule {
        p,
        now,
        who,
        years,
        pays,
        scale,
        effects,
    }
}

#[rustfmt::skip]
pub static RULES: &[Rule] = &[
    rule(P::PayrollTax, 0.124, "Federal", 1.0, Nothing, 1.0, &[]),
    rule(P::PayrollCap, 0.0, "Federal", 1.0, Nothing, 1.0, &[]),
    rule(P::TopTax, 0.0, "Federal", 1.0, Nothing, 1.0, &[fx(Entry, -0.15, Judgment)]),
    rule(P::DividendTax, 0.0, "Federal", 1.0, Nothing, 1.0, &[fx(Invest, 0.005, Judgment)]),
    rule(P::EstateTax, 0.4, "Federal", 2.0, Nothing, 1.0, &[fx(Levy, 0.0025, Source)]),
    rule(P::StateTaxBreak, 0.5, "Federal", 1.0, Nothing, 1.0, &[fx(Levy, -0.005, Source)]),
    rule(P::BuybackTax, 0.01, "Federal", 1.0, Nothing, 1.0, &[fx(Levy, 0.026, Source)]),
    rule(P::TradeTax, 0.0, "Federal", 1.0, Nothing, 1.0, &[fx(Levy, 2.5, Source), fx(Invest, 0.5, Judgment)]),
    rule(P::MinimumTax, 0.5, "Federal", 2.0, Nothing, 1.0, &[fx(Levy, 0.002, Judgment)]),
    rule(P::Expensing, 1.0, "Federal", 2.0, Nothing, 1.0, &[fx(Invest, -0.006, Source), fx(Levy, -0.003, Judgment)]),
    rule(P::ResearchCredit, 0.07, "Federal and state", 8.0, Nothing, 1.0, &[fx(Output, 0.05, Judgment), fx(Levy, -0.012, Source)]),
    rule(P::TaxPolice, 0.0004, "Federal", 3.0, Buys(&[(KNOW, 1.0)]), 1.0, &[fx(Reach, 17.0, Source)]),
    rule(P::FuelTax, 0.52, "Federal and state", 2.0, Nothing, 1.0, &[fx(Fee, 0.0045, Source), fx(Deaths, -1.0, Judgment)]),
    rule(P::HealthTaxes, 1.0, "All levels", 6.0, Nothing, 1.0, &[fx(Fee, 0.0012, Source), fx(Deaths, -12.0, Judgment)]),
    rule(P::LandValueTax, 0.0, "State and city", 5.0, Nothing, 1.0, &[fx(HomeSupply, 0.002, Source)]),
    rule(P::EmptyHomeTax, 0.0, "City", 3.0, Nothing, 1.0, &[fx(Rent, -0.1, Judgment)]),
    rule(P::RetirementAge, 67.0, "Federal", 14.0, Nothing, 1.0, &[fx(Workers, 0.0035, Source)]),
    rule(P::PensionGrowth, 0.0, "Federal", 1.0, Nothing, 1.0, &[]),
    rule(P::FoodStamps, 0.0033, "Federal and state", 1.0, Cash([1.0, 0.25, 0.1, 0.0, 0.0]), 1.0, &[fx(Workers, -0.2, Judgment)]),
    rule(P::WorkBonus, 0.0021, "Federal", 2.0, Cash([1.0, 0.5, 0.2, 0.0, 0.0]), 1.0, &[fx(Workers, 0.4, Source)]),
    rule(P::Disability, 0.007, "Federal", 3.0, Cash([1.0, 0.25, 0.1, 0.0, 0.0]), 1.0, &[fx(Workers, -1.0, Judgment)]),
    rule(P::Veterans, 0.0062, "Federal", 2.0, Cash([1.0, 0.5, 0.2, 0.0, 0.0]), 1.0, &[fx(Workers, -0.2, Judgment)]),
    rule(P::BabyAccounts, 0.0001, "Federal", 1.0, Shares, 1.0, &[]),
    rule(P::BenefitWeeks, 24.0, "State", 1.0, Nothing, 1.0, &[fx(BenefitReach, 0.01, Source)]),
    rule(P::WorkTests, 0.5, "Federal and state", 2.0, Nothing, 1.0, &[fx(HealthBill, -0.003, Source), fx(Deaths, 7.0, Judgment)]),
    rule(P::SoftCliffs, 0.3, "Federal and state", 2.0, Nothing, 1.0, &[fx(Workers, 0.003, Judgment), fx(Fee, -0.002, Judgment)]),
    rule(P::RightToWork, 0.5, "State", 5.0, Nothing, 1.0, &[fx(UnionPower, -0.06, Source)]),
    rule(P::Overtime, 0.15, "Federal and state", 2.0, Nothing, 1.0, &[fx(LowPay, 0.004, Judgment), fx(Output, -0.002, Judgment)]),
    rule(P::GigRules, 0.2, "State and city", 2.0, Nothing, 1.0, &[fx(LowPay, 0.002, Judgment), fx(Services, -0.006, Judgment)]),
    rule(P::PaidLeave, 3.0, "State", 3.0, Nothing, 1.0, &[fx(Births, 0.0005, Judgment), fx(Output, -0.00003, Judgment)]),
    rule(P::SickLeave, 0.6, "State and city", 2.0, Nothing, 1.0, &[fx(Pandemic, -0.15, Judgment), fx(Deaths, -2.0, Judgment), fx(Output, -0.001, Judgment)]),
    rule(P::WorkSafety, 0.5, "Federal and state", 3.0, Nothing, 1.0, &[fx(Deaths, -4.0, Judgment), fx(Output, -0.003, Judgment)]),
    rule(P::PrevailingWage, 0.6, "Federal and state", 2.0, Nothing, 1.0, &[fx(InfraCost, 0.13, Source), fx(LowPay, 0.001, Judgment)]),
    rule(P::LayoffNotice, 1.5, "Federal and state", 2.0, Nothing, 1.0, &[fx(Workers, -0.0004, Judgment), fx(Entry, -0.01, Judgment), fx(OfficeAi, -0.02, Judgment)]),
    rule(P::WageInsurance, 0.01, "Federal", 3.0, Nothing, 1.0, &[fx(Workers, 0.003, Source)]),
    rule(P::WorkerBoards, 0.0, "Federal and state", 4.0, Nothing, 1.0, &[fx(Invest, -0.001, Source)]),
    rule(P::PublicInsurance, 0.0, "Federal", 4.0, Cash([1.0, 1.0, 1.0, 1.0, 1.0]), 0.06, &[fx(Services, 0.008, Judgment), fx(Workers, -0.003, Judgment), fx(Deaths, -18.0, Judgment)]),
    rule(P::MedicaidReach, 0.8, "State", 3.0, Nothing, 1.0, &[fx(HealthBill, 0.005, Judgment), fx(Deaths, -15.0, Source)]),
    rule(P::InsuranceAid, 0.003, "Federal", 2.0, Cash([0.4, 1.0, 1.0, 0.4, 0.0]), 1.0, &[fx(Deaths, -1500.0, Judgment)]),
    rule(P::DrugPrices, 0.15, "Federal", 6.0, Nothing, 1.0, &[fx(HealthBill, -0.004, Source), fx(Output, -0.001, Judgment)]),
    rule(P::DrugApproval, 0.5, "Federal", 6.0, Nothing, 1.0, &[fx(Deaths, -6.0, Judgment)]),
    rule(P::NurseRights, 0.55, "State", 3.0, Nothing, 1.0, &[fx(Services, 0.002, Judgment), fx(HealthBill, -0.0005, Judgment)]),
    rule(P::HospitalPermits, 0.6, "State", 6.0, Nothing, 1.0, &[fx(HealthBill, 0.001, Source)]),
    rule(P::DoctorSlots, 1.0, "Federal", 12.0, Nothing, 1.0, &[fx(Services, 0.003, Judgment), fx(Deaths, -4.0, Judgment)]),
    rule(P::MalpracticeCaps, 0.5, "State", 4.0, Nothing, 1.0, &[fx(HealthBill, -0.0005, Source)]),
    rule(P::PandemicPlan, 0.0003, "Federal", 3.0, Buys(&[(KNOW, 0.5), (MANUF, 0.5)]), 1.0, &[fx(Pandemic, -150.0, Judgment)]),
    rule(P::VaccineRules, 0.8, "State", 4.0, Nothing, 1.0, &[fx(Deaths, -15.0, Judgment), fx(Pandemic, -0.2, Judgment)]),
    rule(P::AddictionCare, 0.0012, "All levels", 4.0, Buys(&[(SERVICE, 1.0)]), 1.0, &[fx(Deaths, -8000.0, Judgment), fx(Workers, 0.5, Judgment)]),
    rule(P::PreK, 0.0009, "Federal and state", 10.0, Buys(&[(SERVICE, 0.7), (KNOW, 0.3)]), 1.0, &[fx(Workers, 0.4, Judgment), fx(Output, 0.8, Judgment)]),
    rule(P::CollegeAid, 0.0015, "Federal and state", 8.0, Cash([1.0, 0.8, 0.5, 0.2, 0.0]), 1.0, &[fx(Knowledge, 1.0, Judgment)]),
    rule(P::DebtRelief, 0.05, "Federal", 1.0, Cash([0.1, 0.3, 0.7, 1.0, 0.0]), 0.0054, &[]),
    rule(P::SchoolVouchers, 0.2, "State", 4.0, Cash([0.4, 1.0, 1.0, 0.4, 0.0]), 0.002, &[]),
    rule(P::Apprentices, 0.0001, "Federal and state", 5.0, Buys(&[(KNOW, 1.0)]), 1.0, &[fx(Goods, 3.0, Judgment), fx(Machines, 3.0, Judgment), fx(Workers, 0.5, Judgment)]),
    rule(P::AiTesting, 0.2, "Federal and state", 1.0, Nothing, 1.0, &[fx(AiProgress, -0.1, Judgment), fx(AiRisk, -0.7, Judgment), fx(AiOwners, 0.03, Judgment)]),
    rule(P::ComputeLimit, 0.0, "Federal", 1.0, Nothing, 1.0, &[fx(AiProgress, -1.6, Judgment), fx(AiRisk, -1.0, Judgment)]),
    rule(P::AiLiability, 0.3, "Federal and state", 2.0, Nothing, 1.0, &[fx(OfficeAi, -0.12, Judgment), fx(Robots, -0.1, Judgment), fx(AiRisk, -0.4, Judgment), fx(AiCare, 0.3, Judgment)]),
    rule(P::AiDecisions, 0.15, "State", 2.0, Nothing, 1.0, &[fx(OfficeAi, -0.1, Judgment), fx(Knowledge, -0.004, Judgment), fx(AiCare, 0.3, Judgment)]),
    rule(P::HumanSignoff, 0.4, "State", 2.0, Nothing, 1.0, &[fx(OfficeAiLimit, -0.35, Judgment), fx(AiCare, 0.3, Judgment)]),
    rule(P::AiPatchwork, 0.3, "Federal and state", 1.0, Nothing, 1.0, &[fx(OfficeAi, -0.05, Judgment), fx(Entry, -0.05, Judgment), fx(Knowledge, -0.002, Judgment)]),
    rule(P::AiCopyright, 0.15, "Federal", 2.0, Nothing, 1.0, &[fx(AiProgress, -0.05, Judgment), fx(AiOwners, 0.02, Judgment), fx(Knowledge, 0.001, Judgment)]),
    rule(P::AiLabels, 0.2, "Federal and state", 1.0, Nothing, 1.0, &[fx(AiCare, 0.15, Judgment), fx(Knowledge, -0.0005, Judgment)]),
    rule(P::Privacy, 0.35, "Federal and state", 2.0, Nothing, 1.0, &[fx(Entry, -0.1, Source), fx(AiProgress, -0.03, Judgment), fx(Knowledge, -0.002, Judgment), fx(AiCare, 0.15, Judgment)]),
    rule(P::OpenModels, 0.9, "Federal", 2.0, Nothing, 1.0, &[fx(AiOwners, -0.1, Judgment), fx(OfficeAi, 0.08, Judgment), fx(AiRisk, 0.4, Judgment)]),
    rule(P::AiAntitrust, 0.15, "Federal", 3.0, Nothing, 1.0, &[fx(AiOwners, -0.25, Judgment), fx(AiProgress, -0.05, Judgment), fx(Compute, 0.02, Judgment)]),
    rule(P::ChipControls, 0.6, "Federal", 1.0, Nothing, 1.0, &[fx(Compute, -0.03, Judgment), fx(AiRisk, -0.1, Judgment)]),
    rule(P::PublicCompute, 0.00003, "Federal", 2.0, Buys(&[(COMPUTE, 1.0)]), 1.0, &[fx(AiProgress, 15.0, Judgment), fx(AiOwners, -10.0, Judgment)]),
    rule(P::AiSafetyMoney, 0.00002, "Federal", 3.0, Buys(&[(KNOW, 1.0)]), 1.0, &[fx(AiRisk, -300.0, Judgment), fx(AiCare, 50.0, Judgment)]),
    rule(P::SelfDriving, 0.35, "Federal and state", 8.0, Nothing, 1.0, &[fx(Robots, 0.25, Judgment), fx(Deaths, -10.0, Judgment)]),
    rule(P::RobotRules, 0.3, "Federal and state", 2.0, Nothing, 1.0, &[fx(Robots, -0.15, Judgment), fx(Deaths, -0.3, Judgment)]),
    rule(P::DataCenterLimits, 0.1, "State and city", 2.0, Nothing, 1.0, &[fx(DataCenters, -1.2, Judgment), fx(Compute, -0.1, Judgment), fx(AiProgress, -0.25, Judgment)]),
    rule(P::DataCenterBreaks, 0.0003, "State", 2.0, Sector(COMPUTE), 1.0, &[fx(DataCenters, 150.0, Judgment)]),
    rule(P::DataCenterPays, 0.3, "State", 2.0, Nothing, 1.0, &[fx(PowerPrice, -0.03, Judgment), fx(DataCenters, -0.1, Judgment), fx(Compute, -0.01, Judgment)]),
    rule(P::AiInGovernment, 0.15, "All levels", 4.0, Nothing, 1.0, &[fx(HealthBill, -0.001, Judgment), fx(Output, 0.001, Judgment), fx(AiCare, -0.1, Judgment)]),
    rule(P::FarmAid, 0.0013, "Federal", 1.0, Sector(FOOD), 1.0, &[]),
    rule(P::EthanolRule, 1.0, "Federal", 2.0, Nothing, 1.0, &[fx(Food, -0.008, Judgment), fx(Energy, 0.002, Judgment)]),
    rule(P::ChipAid, 0.0007, "Federal", 4.0, Sector(MACHINE), 1.0, &[fx(ChipSafety, -150.0, Judgment)]),
    rule(P::FactoryAid, 0.0006, "Federal and state", 3.0, Sector(MANUF), 1.0, &[]),
    rule(P::LocalDeals, 0.001, "State and city", 2.0, Owners, 1.0, &[]),
    rule(P::SmallFirmAid, 0.0002, "Federal and state", 3.0, Buys(&[(KNOW, 1.0)]), 1.0, &[fx(Entry, 60.0, Judgment)]),
    rule(P::ExportAid, 0.00005, "Federal", 1.0, Sector(MACHINE), 1.0, &[]),
    rule(P::FossilAid, 0.0003, "Federal", 2.0, Sector(ENERGY), 1.0, &[fx(GasCost, -1500.0, Judgment)]),
    rule(P::NuclearAid, 0.0002, "Federal", 3.0, Buys(&[(MACHINE, 1.0)]), 1.0, &[fx(NuclearCost, -9000.0, Judgment)]),
    rule(P::CarAid, 0.0, "Federal and state", 3.0, Cash([0.1, 0.4, 0.7, 1.0, 1.0]), 1.0, &[fx(PowerNeed, 10.0, Judgment), fx(Deaths, -300.0, Judgment)]),
    rule(P::Broadband, 0.0003, "Federal and state", 4.0, Buys(&[(MACHINE, 1.0)]), 1.0, &[fx(Knowledge, 1.5, Judgment)]),
    rule(P::Transit, 0.0025, "All levels", 4.0, Buys(&[(SERVICE, 0.7), (MACHINE, 0.3)]), 1.0, &[fx(Output, 0.4, Judgment), fx(Deaths, -200.0, Judgment)]),
    rule(P::BuyerAid, 0.0001, "Federal and state", 1.0, Cash([0.4, 1.0, 1.0, 0.4, 0.0]), 1.0, &[fx(HomeDemand, 6.0, Judgment)]),
    rule(P::RentAid, 0.0018, "Federal", 2.0, Cash([1.0, 0.25, 0.1, 0.0, 0.0]), 1.0, &[fx(Rent, 0.5, Source)]),
    rule(P::PublicHomes, 0.0005, "All levels", 4.0, Buys(&[(MACHINE, 0.8), (SERVICE, 0.2)]), 1.0, &[fx(HomeSupply, 0.26, Judgment)]),
    rule(P::StormDefense, 0.0004, "All levels", 6.0, Buys(&[(MACHINE, 1.0)]), 1.0, &[fx(Disaster, -200.0, Source)]),
    rule(P::ForeignAid, 0.0012, "Federal", 1.0, Buys(&[(FOOD, 0.3), (MANUF, 0.4), (SERVICE, 0.3)]), 1.0, &[]),
    rule(P::PlantCarbon, 0.1, "Federal", 4.0, Nothing, 1.0, &[fx(CoalExit, 0.05, Judgment), fx(GasCost, 6.0, Judgment)]),
    rule(P::AirRules, 0.6, "Federal and state", 6.0, Nothing, 1.0, &[fx(Deaths, -30.0, Judgment), fx(CoalExit, 0.02, Judgment), fx(Energy, -0.01, Judgment), fx(Goods, -0.006, Judgment)]),
    rule(P::WaterRules, 0.5, "Federal and state", 6.0, Nothing, 1.0, &[fx(Deaths, -2.0, Judgment), fx(Food, -0.004, Judgment), fx(Goods, -0.002, Judgment)]),
    rule(P::CarRules, 0.2, "Federal and state", 8.0, Nothing, 1.0, &[fx(Machines, -0.008, Judgment), fx(Energy, 0.01, Judgment), fx(Deaths, -2.0, Judgment)]),
    rule(P::ApplianceRules, 0.5, "Federal", 12.0, Nothing, 1.0, &[fx(PowerNeed, -0.06, Judgment), fx(Goods, -0.002, Judgment)]),
    rule(P::BuildingCodes, 0.5, "State and city", 12.0, Nothing, 1.0, &[fx(HomeCost, 0.04, Judgment), fx(PowerNeed, -0.02, Judgment), fx(Disaster, -0.15, Judgment)]),
    rule(P::MethaneRules, 0.3, "Federal and state", 3.0, Nothing, 1.0, &[fx(GasCost, 1.5, Judgment)]),
    rule(P::Drilling, 0.5, "Federal", 5.0, Nothing, 1.0, &[fx(GasCost, -3.0, Judgment), fx(Energy, 0.008, Judgment)]),
    rule(P::FrackingBan, 0.05, "State", 3.0, Nothing, 1.0, &[fx(GasCost, 25.0, Judgment), fx(Energy, -0.1, Judgment)]),
    rule(P::GasExports, 1.0, "Federal", 4.0, Nothing, 1.0, &[fx(GasCost, 3.0, Judgment), fx(Energy, -0.004, Judgment)]),
    rule(P::SolarTariffs, 0.5, "Federal", 2.0, Nothing, 1.0, &[fx(CleanCost, 6.0, Judgment)]),
    rule(P::GridSiting, 0.2, "Federal", 5.0, Nothing, 1.0, &[fx(GridSpeed, 0.25, Judgment)]),
    rule(P::PowerMarkets, 0.6, "State", 4.0, Nothing, 1.0, &[fx(PowerPrice, -0.03, Judgment)]),
    rule(P::GridReserve, 0.5, "Federal and state", 3.0, Nothing, 1.0, &[fx(PowerPrice, 0.015, Judgment), fx(Disaster, -0.05, Judgment)]),
    rule(P::ImpactFees, 12.0, "City", 3.0, Nothing, 1.0, &[fx(HomeCost, 0.0025, Judgment)]),
    rule(P::AffordableQuota, 0.1, "City", 3.0, Nothing, 1.0, &[fx(HomeCost, 0.04, Judgment), fx(Rent, -0.002, Judgment)]),
    rule(P::FactoryHomes, 0.3, "State and city", 5.0, Nothing, 1.0, &[fx(HomeCost, -0.06, Judgment)]),
    rule(P::OfficeHomes, 0.3, "City", 4.0, Nothing, 1.0, &[fx(HomeSupply, 0.0005, Judgment)]),
    rule(P::ShortRentals, 0.15, "City", 2.0, Nothing, 1.0, &[fx(Rent, -0.012, Source)]),
    rule(P::LandlordLimits, 0.05, "Federal and state", 2.0, Nothing, 1.0, &[fx(HomeDemand, -0.01, Judgment), fx(Rent, 0.005, Judgment)]),
    rule(P::EvictionRules, 0.3, "State and city", 2.0, Nothing, 1.0, &[fx(Rent, 0.01, Judgment)]),
    rule(P::InsuranceCaps, 0.3, "State", 5.0, Nothing, 1.0, &[fx(HomeDemand, 0.006, Judgment), fx(Disaster, 0.12, Judgment)]),
    rule(P::LoanLimits, 0.5, "Federal", 3.0, Nothing, 1.0, &[fx(Credit, -0.25, Judgment), fx(Crisis, -0.4, Judgment), fx(HomeDemand, -0.03, Judgment)]),
    rule(P::LoanGuarantee, 0.7, "Federal", 3.0, Nothing, 1.0, &[fx(Credit, 0.12, Judgment), fx(Crisis, 0.15, Judgment), fx(HomeDemand, 0.02, Judgment)]),
    rule(P::StressTests, 0.6, "Federal", 2.0, Nothing, 1.0, &[fx(Crisis, -0.35, Judgment), fx(Credit, -0.04, Judgment)]),
    rule(P::ShadowRules, 0.2, "Federal", 2.0, Nothing, 1.0, &[fx(Crisis, -0.3, Judgment), fx(Invest, 0.001, Judgment)]),
    rule(P::CardCap, 0.1, "Federal and state", 1.0, Nothing, 1.0, &[fx(Credit, -0.08, Judgment)]),
    rule(P::BankruptcyEase, 0.5, "Federal", 3.0, Nothing, 1.0, &[fx(Entry, 0.2, Source), fx(Invest, 0.001, Judgment)]),
    rule(P::DebtCeiling, 0.5, "Federal", 1.0, Nothing, 1.0, &[fx(BondRate, 0.0002, Source)]),
    rule(P::FedPressure, 0.2, "Federal", 2.0, Nothing, 1.0, &[fx(InflationDrift, 0.012, Judgment), fx(BondRate, 0.004, Judgment)]),
    rule(P::Retaliation, 0.3, "Federal", 1.0, Nothing, 1.0, &[fx(Food, -0.01, Judgment), fx(Machines, -0.008, Judgment)]),
    rule(P::BuyAmerican, 0.5, "Federal", 2.0, Nothing, 1.0, &[fx(InfraCost, 0.06, Judgment), fx(Goods, 0.002, Judgment)]),
    rule(P::ShippingRule, 1.0, "Federal", 4.0, Nothing, 1.0, &[fx(Output, -0.0015, Source)]),
    rule(P::SkilledVisas, 0.35, "Federal", 2.0, Nothing, 1.0, &[fx(Knowledge, 0.008, Source)]),
    rule(P::Deportations, 0.001, "Federal", 1.0, Buys(&[(SERVICE, 1.0)]), 0.8, &[fx(Food, -3.0, Judgment), fx(Services, -0.8, Judgment)]),
    rule(P::FarmVisas, 0.3, "Federal", 2.0, Nothing, 1.0, &[fx(Food, 0.015, Judgment)]),
    rule(P::LegalStatus, 0.0, "Federal", 5.0, Nothing, 1.0, &[fx(Output, 0.002, Judgment), fx(Reach, 0.002, Judgment), fx(LowPay, 0.001, Judgment)]),
    rule(P::Patents, 0.6, "Federal", 10.0, Nothing, 1.0, &[fx(Markup, 0.02, Judgment), fx(Output, 0.002, Judgment)]),
    rule(P::LawsuitLimits, 0.4, "State", 4.0, Nothing, 1.0, &[fx(Output, 0.002, Judgment), fx(Deaths, 1.0, Judgment)]),
    rule(P::RepairRight, 0.3, "State", 3.0, Nothing, 1.0, &[fx(Markup, -0.003, Judgment)]),
    rule(P::JunkFees, 0.3, "Federal and state", 1.0, Nothing, 1.0, &[fx(Markup, -0.004, Judgment)]),
    rule(P::FirmReports, 0.5, "Federal", 3.0, Nothing, 1.0, &[fx(Entry, -0.05, Judgment), fx(Crisis, -0.1, Judgment)]),
    rule(P::FirmPermits, 3.0, "State and city", 2.0, Nothing, 1.0, &[fx(Entry, -0.02, Judgment)]),
    rule(P::Police, 0.0047, "State and city", 3.0, Buys(&[(SERVICE, 1.0)]), 1.0, &[fx(Deaths, -2400.0, Source)]),
    rule(P::Prisons, 550.0, "Federal and state", 5.0, Buys(&[(SERVICE, 1.0)]), 0.0000055, &[fx(Workers, -0.000012, Judgment), fx(Deaths, -0.004, Judgment)]),
    rule(P::DrugLaws, 0.35, "Federal and state", 3.0, Nothing, 1.0, &[fx(Fee, 0.0006, Judgment), fx(Workers, 0.0005, Judgment), fx(Deaths, 1.0, Judgment)]),
    rule(P::GunRules, 0.35, "Federal and state", 8.0, Nothing, 1.0, &[fx(Deaths, -5.0, Judgment)]),
    rule(P::RoadSafety, 0.4, "All levels", 6.0, Nothing, 1.0, &[fx(Deaths, -8.0, Judgment), fx(Output, -0.0005, Judgment)]),
    rule(P::StateGrants, 0.037, "Federal", 1.0, Nothing, 1.0, &[]),
    rule(P::BalancedBudgets, 0.95, "State", 1.0, Nothing, 1.0, &[]),
    rule(P::RainyFunds, 0.128, "State", 1.0, Nothing, 1.0, &[]),
    rule(P::GapByTax, 0.35, "State", 1.0, Nothing, 1.0, &[]),
    rule(P::StateTax, 0.0, "State and city", 1.0, Nothing, 1.0, &[]),
    rule(P::TaxTruce, 0.0, "State", 3.0, Nothing, 1.0, &[fx(Levy, 0.001, Judgment), fx(Markup, 0.001, Judgment)]),
    rule(P::StateMinWage, 1.0, "State", 1.0, Nothing, 1.0, &[]),
    rule(P::StatePensions, 1.0, "State", 1.0, Nothing, 1.0, &[]),
    rule(P::LawFights, 0.0, "Federal", 1.0, Nothing, 1.0, &[]),
    rule(P::PartyAgenda, 0.0, "Federal", 1.0, Nothing, 1.0, &[]),
    rule(P::CampaignLimits, 0.2, "Federal and state", 4.0, Nothing, 1.0, &[fx(Markup, -0.001, Judgment)]),
    rule(P::Filibuster, 1.0, "Federal", 1.0, Nothing, 1.0, &[]),
    rule(P::ChildCredit, 0.0042, "Federal", 2.0, Cash([1.0, 0.8, 0.6, 0.4, 0.0]), 1.0, &[fx(Births, 2.0, Judgment), fx(Workers, -0.2, Judgment), fx(Deaths, -300.0, Judgment)]),
    rule(P::EqualPay, 0.4, "Federal and state", 5.0, Nothing, 1.0, &[fx(Workers, 0.002, Judgment), fx(Output, 0.001, Judgment)]),
    rule(P::StudentPayments, 1.0, "Federal", 1.0, Nothing, 1.0, &[]),
    rule(P::MedicareAge, 65.0, "Federal", 2.0, Nothing, 1.0, &[]),
    rule(P::InsurerLimits, 0.5, "Federal and state", 2.0, Nothing, 1.0, &[fx(Markup, -0.0015, Judgment)]),
    rule(P::HospitalPrices, 0.1, "Federal and state", 4.0, Nothing, 1.0, &[fx(HealthBill, -0.002, Judgment), fx(Services, 0.004, Judgment)]),
    rule(P::HospitalMergers, 0.3, "Federal and state", 8.0, Nothing, 1.0, &[fx(HealthBill, -0.0006, Judgment), fx(Markup, -0.001, Judgment)]),
    rule(P::CoverageMandate, 0.1, "Federal and state", 2.0, Nothing, 1.0, &[fx(Fee, 0.0002, Judgment)]),
    rule(P::EmployerBreak, 1.0, "Federal", 3.0, Nothing, 1.0, &[fx(Levy, -0.011, Judgment)]),
    rule(P::TariffChina, 0.0, "Federal", 1.0, Nothing, 1.0, &[]),
    rule(P::TariffEu, 0.0, "Federal", 1.0, Nothing, 1.0, &[]),
    rule(P::TariffMexico, 0.0, "Federal", 1.0, Nothing, 1.0, &[]),
    rule(P::TariffCanada, 0.0, "Federal", 1.0, Nothing, 1.0, &[]),
    rule(P::TariffJapan, 0.0, "Federal", 1.0, Nothing, 1.0, &[]),
    rule(P::TariffRest, 0.0, "Federal", 1.0, Nothing, 1.0, &[]),
    rule(P::NorthTrade, 0.9, "Federal", 2.0, Nothing, 1.0, &[]),
    rule(P::MineralStock, 0.00005, "Federal", 4.0, Buys(&[(METAL, 1.0)]), 1.0, &[]),
    rule(P::WaterRights, 0.2, "Federal and state", 4.0, Nothing, 1.0, &[fx(Food, -0.008, Judgment), fx(HomeCost, -0.004, Judgment)]),
    rule(P::FarmZoning, 0.3, "State and city", 8.0, Nothing, 1.0, &[fx(Food, 0.002, Judgment), fx(HomeCost, 0.015, Judgment), fx(CleanCost, 1.0, Judgment)]),
    rule(P::TribalLand, 0.4, "Federal", 6.0, Nothing, 1.0, &[fx(Energy, 0.003, Judgment), fx(Output, 0.0006, Judgment)]),
    rule(P::Territories, 0.4, "Federal", 2.0, Cash([1.0, 0.3, 0.1, 0.0, 0.0]), 0.0004, &[fx(HealthBill, 0.0002, Judgment)]),
    rule(P::Gambling, 0.6, "State", 3.0, Nothing, 1.0, &[fx(Fee, 0.0008, Judgment), fx(Credit, -0.01, Judgment), fx(Deaths, 0.4, Judgment)]),
    rule(P::NetNeutrality, 0.2, "Federal and state", 3.0, Nothing, 1.0, &[fx(Entry, 0.02, Judgment), fx(Invest, 0.0002, Judgment)]),
    rule(P::TipBreak, 1.0, "Federal", 1.0, Nothing, 1.0, &[fx(Fee, -0.0018, Judgment)]),
    rule(P::DeathGains, 0.0, "Federal", 4.0, Nothing, 1.0, &[fx(Levy, 0.0015, Source)]),
    rule(P::RoadTolls, 0.05, "City and state", 2.0, Nothing, 1.0, &[fx(Fee, 0.0003, Judgment), fx(Output, 0.0008, Judgment), fx(Deaths, -0.4, Judgment)]),
    rule(P::SugarQuota, 1.0, "Federal", 2.0, Nothing, 1.0, &[fx(Food, 0.001, Judgment), fx(Fee, 0.0001, Judgment)]),
    rule(P::DisasterAid, 1.0, "Federal", 1.0, Buys(&[(MANUF, 0.6), (SERVICE, 0.4)]), 0.0012, &[fx(Disaster, -0.08, Judgment)]),
    rule(P::AirTraffic, 0.0011, "Federal", 8.0, Buys(&[(MACHINE, 0.4), (SERVICE, 0.6)]), 1.0, &[fx(Output, 0.8, Judgment)]),
    rule(P::FreightWays, 0.0006, "Federal and state", 8.0, Buys(&[(MANUF, 0.5), (MACHINE, 0.3), (SERVICE, 0.2)]), 1.0, &[fx(Output, 0.8, Judgment)]),
    rule(P::CleanPipes, 0.4, "Federal and state", 10.0, Buys(&[(MANUF, 0.5), (SERVICE, 0.5)]), 0.00015, &[fx(Deaths, -1.5, Judgment), fx(Output, 0.0005, Judgment)]),
    rule(P::ParkingRules, 0.8, "City", 8.0, Nothing, 1.0, &[fx(HomeCost, 0.03, Source), fx(HomeSupply, -0.0004, Source)]),
    rule(P::OneStair, 0.15, "City and state", 8.0, Nothing, 1.0, &[fx(HomeCost, -0.012, Judgment), fx(HomeSupply, 0.0002, Judgment)]),
    rule(P::HomelessAid, 0.0004, "All levels", 3.0, Buys(&[(SERVICE, 1.0)]), 1.0, &[fx(Deaths, -1500.0, Judgment), fx(Workers, 0.2, Judgment)]),
    rule(P::AutoSaving, 0.45, "Federal and state", 5.0, Nothing, 1.0, &[fx(Invest, -0.0008, Judgment)]),
    rule(P::LongCare, 0.1, "Federal and state", 4.0, Nothing, 1.0, &[fx(HealthBill, 0.006, Judgment), fx(Workers, 0.003, Judgment)]),
    rule(P::FreshStart, 0.3, "Federal and state", 5.0, Nothing, 1.0, &[fx(Workers, 0.0015, Judgment)]),
    rule(P::SchoolMeals, 0.3, "Federal and state", 4.0, Cash([1.0, 0.8, 0.6, 0.2, 0.0]), 0.0005, &[fx(Output, 0.0004, Judgment)]),
    rule(P::TeacherPay, 0.0, "State and city", 18.0, Cash([0.0, 0.0, 0.3, 1.0, 0.0]), 0.0095, &[fx(Output, 0.012, Judgment)]),
    rule(P::ForeignStudents, 1.0, "Federal", 6.0, Nothing, 1.0, &[fx(Knowledge, 0.008, Judgment), fx(Entry, 0.02, Judgment)]),
    rule(P::SkillFee, 100.0, "Federal", 4.0, Nothing, 1.0, &[fx(Knowledge, -0.00002, Judgment)]),
    rule(P::ForeignOwners, 0.5, "Federal", 3.0, Nothing, 1.0, &[fx(Invest, 0.0008, Judgment), fx(ChipSafety, 0.04, Judgment)]),
    rule(P::SmallParcels, 0.0, "Federal", 1.0, Nothing, 1.0, &[fx(Fee, -0.0003, Judgment), fx(Goods, -0.0005, Judgment)]),
    rule(P::PayPosting, 0.35, "State", 3.0, Nothing, 1.0, &[fx(LowPay, 0.0004, Judgment)]),
    rule(P::WorkerWatch, 0.1, "Federal and state", 3.0, Nothing, 1.0, &[fx(OfficeAi, -0.04, Judgment), fx(LowPay, 0.0002, Judgment)]),
    rule(P::NationalService, 0.0, "Federal", 3.0, Cash([1.0, 0.6, 0.6, 0.2, 0.0]), 0.004, &[fx(Workers, -0.006, Judgment), fx(Services, 0.002, Judgment)]),
    rule(P::CardFees, 0.3, "Federal", 2.0, Nothing, 1.0, &[fx(Markup, -0.0008, Judgment), fx(Credit, -0.01, Judgment)]),
    rule(P::DigitalDollar, 0.0, "Federal", 4.0, Nothing, 1.0, &[fx(Credit, -0.03, Judgment), fx(Markup, -0.0005, Judgment), fx(Levy, 0.0002, Judgment)]),
    rule(P::PlatformDuty, 0.1, "Federal", 3.0, Nothing, 1.0, &[fx(Services, -0.002, Judgment), fx(AiCare, 0.1, Judgment)]),
    rule(P::KidsOnline, 0.3, "Federal and state", 3.0, Nothing, 1.0, &[fx(Deaths, -0.3, Judgment), fx(Services, -0.0004, Judgment)]),
    rule(P::CyberRules, 0.4, "Federal and state", 4.0, Nothing, 1.0, &[fx(Output, 0.0008, Judgment), fx(Crisis, -0.03, Judgment), fx(AiRisk, -0.08, Judgment)]),
    rule(P::AgentRules, 0.05, "Federal and state", 2.0, Nothing, 1.0, &[fx(OfficeAi, -0.08, Judgment), fx(AiRisk, -0.12, Judgment), fx(AiCare, 0.1, Judgment)]),
    rule(P::AiReports, 0.2, "Federal and state", 2.0, Nothing, 1.0, &[fx(AiRisk, -0.1, Judgment), fx(AiProgress, -0.01, Judgment)]),
    rule(P::AiNotice, 0.05, "Federal and state", 2.0, Nothing, 1.0, &[fx(OfficeAi, -0.06, Judgment), fx(LowPay, 0.0002, Judgment)]),
    rule(P::AiArms, 0.3, "Federal", 4.0, Nothing, 1.0, &[fx(AiRisk, -0.08, Judgment)]),
    rule(P::SafeBudget, 0.0, "Federal", 1.0, Nothing, 1.0, &[]),
    rule(P::FairMaps, 0.25, "State", 4.0, Nothing, 1.0, &[]),
    rule(P::CourtTerms, 0.0, "Federal", 4.0, Nothing, 1.0, &[]),
    rule(P::NewStates, 0.0, "Federal", 4.0, Nothing, 1.0, &[]),
];

/// Position of the first policy that is in [`RULES`]. The rest follow in the same order.
const FIRST: usize = P::PayrollTax as usize;

pub fn rule_of(p: P) -> Option<&'static Rule> {
    (p as usize).checked_sub(FIRST).and_then(|i| RULES.get(i))
}

impl Rule {
    pub fn costs(&self) -> bool {
        !matches!(self.pays, Nothing)
    }

    /// The level that changes are measured from.
    pub fn neutral(&self, local: bool) -> f64 {
        if self.costs() && !local {
            0.0
        } else {
            self.now
        }
    }
}

/// Starting levels for a nation without its own states and cities.
pub fn neutral_policies() -> Vec<f64> {
    let mut v = vec![0.0; NP];
    for r in RULES {
        v[r.p as usize] = r.neutral(false);
    }
    v
}

/// Effects of a policy at its lowest and highest setting next to 2025, in words.
pub fn explain(p: P) -> Vec<String> {
    let Some(r) = rule_of(p) else {
        return Vec::new();
    };
    let d = &POLICIES[p as usize];
    r.effects
        .iter()
        .map(|e| {
            let c = &CHANNELS[e.on as usize];
            let show = |level: f64| {
                let x = (level - r.now) * e.by;
                let x = level_off(x.max(0.0), c.most) - level_off((-x).max(0.0), -c.least);
                match c.unit {
                    Unit::Share => {
                        let x = x * 100.0;
                        let digits = if x.abs() < 1.0 { 2 } else { 0 };
                        format!("{x:+.digits$}%")
                    }
                    Unit::Thousands => {
                        format!("{:+.0}", x * 1000.0)
                    }
                    Unit::Dollars => format!("{:+.1} dollars", x),
                }
            };
            let only = if c.local { ", US from 2025 only" } else { "" };
            format!(
                "{}: {} at the lowest, {} at the highest ({}{only})",
                c.name,
                show(d.min),
                show(d.max),
                e.basis.name()
            )
        })
        .collect()
}

/// What all rules together do now.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Effects {
    /// Change of each policy that people and firms have adjusted to.
    felt: Vec<f64>,
    sum: Vec<f64>,
}

impl Default for Effects {
    fn default() -> Self {
        Self {
            felt: vec![0.0; RULES.len()],
            sum: vec![0.0; NCH],
        }
    }
}

impl Effects {
    pub fn on(&self, c: Ch) -> f64 {
        self.sum[c as usize]
    }

    /// Multiplier for effects that work as a ratio.
    pub fn times(&self, c: Ch) -> f64 {
        self.on(c).exp()
    }

    /// Multiplier on the productivity of one sector.
    pub fn gain(&self, g: usize) -> f64 {
        (self.sum[g] + self.on(Output)).exp()
    }

    /// Change of a policy since 2025, as far as it is felt already.
    pub fn felt(&self, p: P) -> f64 {
        self.felt[p as usize - FIRST]
    }
}

/// Effects of rules that push the same way overlap, so each adds less than the one before. Small
/// sums pass almost unchanged and none goes past `most`.
fn level_off(x: f64, most: f64) -> f64 {
    most * (1.0 - (-x / most.max(1e-9)).exp())
}

impl Nation {
    /// Lets people and firms adjust to the rules in force.
    pub fn feel_rules(&mut self, dt: f64) {
        let local = self.local.is_some();
        let e = &mut self.rules;
        let (mut up, mut down) = ([0.0; NCH], [0.0; NCH]);
        let mut add = |i: usize, x: f64| if x > 0.0 { up[i] += x } else { down[i] += x };
        for (r, felt) in RULES.iter().zip(&mut e.felt) {
            let change = self.policy[r.p as usize] - r.neutral(local);
            // Most rules sit at their neutral level in most nations.
            if change == 0.0 && *felt == 0.0 {
                continue;
            }
            *felt += (change - *felt) * ease(1.5 / r.years, dt);
            for x in r.effects {
                add(x.on as usize, *felt * x.by);
            }
        }
        if let Some(l) = &self.local {
            for (i, &x) in l.push.iter().enumerate() {
                add(i, x);
            }
        }
        for (i, c) in CHANNELS.iter().enumerate() {
            e.sum[i] = level_off(up[i], c.most) - level_off(-down[i], -c.least);
        }
    }

    /// Yearly cost of a program, as a share of GDP.
    pub fn outlay(&self, r: &Rule) -> f64 {
        if !r.costs() {
            return 0.0;
        }
        let part = if r.p == P::FoodStamps {
            1.0 - 0.15 * self.rules.felt(P::WorkTests)
        } else {
            1.0
        };
        self.p(r.p) * r.scale * part
    }

    /// Yearly aid to firms by sector, as a share of GDP.
    pub fn sector_aid(&self) -> [f64; NG] {
        static AID: LazyLock<Vec<(&Rule, usize)>> = LazyLock::new(|| {
            let sector = |r: &'static Rule| match r.pays {
                Sector(g) => Some((r, g)),
                _ => None,
            };
            RULES.iter().filter_map(sector).collect()
        });
        let mut a = [0.0; NG];
        for &(r, g) in AID.iter() {
            a[g] += self.outlay(r);
        }
        a
    }

    /// Payroll tax on wages of an occupation, beyond the taxes of 2025.
    pub fn extra_payroll(&self, class: usize) -> f64 {
        // Pay above the yearly limit is not taxed. Most of it goes to professionals.
        let covered = if class == 3 { 0.6 } else { 0.95 };
        let cap = if class == 3 {
            0.02 * self.p(P::PayrollCap)
        } else {
            0.0
        };
        let now = rule_of(P::PayrollTax).map_or(0.0, |r| r.now);
        covered * (self.p(P::PayrollTax) - now) + cap
    }

    /// Income tax on top incomes, beyond the usual rate.
    pub fn extra_top(&self, class: usize) -> f64 {
        self.p(P::TopTax) * [0.0, 0.0, 0.0, 0.25, 1.0][class]
    }

    /// Deaths per person per year that rules add or prevent.
    pub fn rule_deaths(&self) -> f64 {
        self.rules.on(Deaths) / 342_000.0
    }

    /// Takes a yearly share of GDP from households by income, or gives it back when negative.
    pub fn levy(&mut self, regs: &mut [Region], share: f64, weights: [f64; NC], dt: f64) {
        if share == 0.0 {
            return;
        }
        let due = share * self.flows.gdp * dt;
        let base: f64 = regs
            .iter()
            .flat_map(|r| r.pop.iter().zip(weights))
            .map(|(q, w)| q.income.max(0.0) * w)
            .sum();
        if base <= 0.0 {
            return;
        }
        for r in regs.iter_mut() {
            for (q, w) in r.pop.iter_mut().zip(weights) {
                let x = (due * q.income.max(0.0) * w / base).min(q.money.max(0.0) * 0.5);
                q.money -= x;
                self.treasury += x;
                self.flows.taken += x;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_matches_the_policy_list() {
        assert_eq!(CHANNELS.len(), InflationDrift as usize + 1);
        assert_eq!(NP, FIRST + RULES.len());
        for (i, r) in RULES.iter().enumerate() {
            let d = &POLICIES[r.p as usize];
            assert_eq!(r.p as usize, FIRST + i, "{} is out of order", d.name);
            assert!((d.min..=d.max).contains(&r.now), "{}", d.name);
            assert!(r.years > 0.0, "{}", d.name);
            if let Buys(mix) = r.pays {
                let all: f64 = mix.iter().map(|x| x.1).sum();
                assert!((all - 1.0).abs() < 1e-9, "{}", d.name);
            }
        }
    }

    #[test]
    fn every_policy_does_something() {
        // These act through formulas of their own instead of the table.
        let direct = [
            P::PayrollTax,
            P::PayrollCap,
            P::PensionGrowth,
            P::StateGrants,
            P::BalancedBudgets,
            P::RainyFunds,
            P::GapByTax,
            P::StateTax,
            P::StateMinWage,
            P::StatePensions,
            P::LawFights,
            P::PartyAgenda,
            P::SafeBudget,
            P::FairMaps,
            P::CourtTerms,
            P::NewStates,
            P::Filibuster,
            P::StudentPayments,
            P::MedicareAge,
            P::TariffChina,
            P::TariffEu,
            P::TariffMexico,
            P::TariffCanada,
            P::TariffJapan,
            P::TariffRest,
            P::NorthTrade,
        ];
        for r in RULES {
            let used = r.costs() || !r.effects.is_empty() || direct.contains(&r.p);
            assert!(used, "{}", POLICIES[r.p as usize].name);
        }
    }
}
