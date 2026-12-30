//! Government levers. Every policy is one number, so overrides and replays are uniform.

use crate::tech::T;
use serde::{Deserialize, Serialize};

/// Groups that only matter where a nation tracks its own states and cities.
pub const LOCAL_GROUPS: [&str; 5] = [
    "City rules",
    "State rules",
    "Federal rules",
    "States and cities",
    "Politics",
];

pub struct PolicyDef {
    pub name: &'static str,
    pub group: &'static str,
    pub min: f64,
    pub max: f64,
    pub unit: &'static str,
    pub tech: Option<T>,
    pub note: &'static str,
}

macro_rules! policies {
    ($($id:ident, $name:expr, $group:expr, $min:expr, $max:expr, $unit:expr, $tech:expr, $note:expr;)*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
        #[repr(u16)]
        pub enum P { $($id),* }
        pub const POLICIES: &[PolicyDef] = &[$(PolicyDef {
            name: $name, group: $group, min: $min, max: $max, unit: $unit, tech: $tech, note: $note,
        }),*];
        pub const ALL: &[P] = &[$(P::$id),*];
        pub const NP: usize = ALL.len();
    };
}

policies! {
    IncomeTax, "Income tax", "Taxes", 0.0, 0.7, "%", None, "Tax on wages and dividends.";
    ProfitTax, "Corporate tax", "Taxes", 0.0, 0.7, "%", Some(T::Currency), "Tax on firm profits.";
    SalesTax, "Sales tax", "Taxes", 0.0, 0.3, "%", Some(T::Currency), "Tax on household purchases.";
    LandTax, "Land and tithe tax", "Taxes", 0.0, 0.4, "%", None, "Share of peasant harvest taken by the state.";
    Tariff, "Import tariff", "Taxes", 0.0, 1.0, "%", None, "Tax on imports.";
    WealthTax, "Wealth tax", "Taxes", 0.0, 0.05, "%/yr", Some(T::JointStock), "Yearly tax on money and shares held by owners.";
    CarbonTax, "Carbon tax", "Taxes", 0.0, 1.0, "%", Some(T::Computers), "Surcharge on fossil energy.";
    Military, "Military", "Spending", 0.0, 0.4, "% GDP", None, "Soldiers and equipment.";
    Infrastructure, "Infrastructure", "Spending", 0.0, 0.12, "% GDP", None, "Roads, ports, power and rail.";
    Education, "Education", "Spending", 0.0, 0.12, "% GDP", Some(T::Writing), "Literacy and moves into skilled work.";
    Research, "Public research", "Spending", 0.0, 0.05, "% GDP", Some(T::Writing), "Speeds up technology.";
    Health, "Health care", "Spending", 0.0, 0.15, "% GDP", Some(T::Law), "Lowers mortality. Works far better after germ theory.";
    Stimulus, "Stimulus spending", "Spending", 0.0, 0.4, "% GDP", Some(T::Factory), "Extra public purchases on top of normal programs, such as public works or war orders.";
    Deficit, "Planned deficit", "Spending", -0.05, 0.3, "% GDP", Some(T::Banking), "Spending the government covers by borrowing instead of taxes.";
    SpaceProgram, "Space program", "Spending", 0.0, 0.05, "% GDP", Some(T::Computers), "Public launches and research. Speeds up space technology.";
    GreenSubsidy, "Clean energy subsidy", "Spending", 0.0, 0.05, "% GDP", Some(T::Computers), "Pays for clean power, grids and storage.";
    FoodRelief, "Food relief", "Spending", 0.0, 1.0, "%", None, "Share of the hunger gap the state tries to cover.";
    Unemployment, "Unemployment benefit", "Welfare", 0.0, 0.9, "% wage", Some(T::Factory), "Share of the average wage paid to the jobless.";
    Ubi, "Universal basic income", "Welfare", 0.0, 0.6, "% GDP/person", Some(T::Fiat), "Equal payment to everyone.";
    NegativeTax, "Negative income tax", "Welfare", 0.0, 0.6, "% GDP/person", Some(T::Fiat), "Income floor. Half of any shortfall is topped up.";
    Checks, "Stimulus checks", "Welfare", 0.0, 0.3, "% GDP", Some(T::Factory), "Equal cash payments to everyone, meant for emergencies.";
    WageSubsidy, "Wage subsidy", "Welfare", 0.0, 0.5, "%", Some(T::Factory), "State pays part of the cost of human labor.";
    MinWage, "Minimum wage", "Work", 0.0, 0.8, "% avg wage", Some(T::Factory), "Wage floor.";
    Unions, "Union power", "Work", 0.0, 1.0, "%", Some(T::Factory), "Raises pay for ordinary workers and makes pay cuts rare.";
    WorkWeek, "Work week", "Work", 20.0, 70.0, "hours", None, "Shorter weeks share the same work between more people.";
    JobGuarantee, "Public job guarantee", "Work", 0.0, 1.0, "%", Some(T::Factory), "Share of the jobless hired for public works.";
    Retraining, "Retraining", "Work", 0.0, 0.03, "% GDP", Some(T::Electricity), "Speeds up moves between occupations.";
    AutomationTax, "Automation tax", "AI", 0.0, 2.0, "%", Some(T::MachineLearning), "Tax on each job task done by AI.";
    ComputeTax, "Compute tax", "AI", 0.0, 1.0, "%", Some(T::MachineLearning), "Extra tax on compute company profits.";
    WealthFund, "Public wealth fund", "AI", 0.0, 0.05, "%/yr", Some(T::JointStock), "Share of all equity moved to the public each year. Pays equal dividends.";
    AiOfficeCap, "Cap on office AI", "AI", 0.0, 1.0, "%", Some(T::MachineLearning), "Largest share of office tasks AI may do.";
    AiPhysicalCap, "Cap on robots", "AI", 0.0, 1.0, "%", Some(T::MachineLearning), "Largest share of physical tasks robots may do.";
    AiSlowdown, "AI licensing", "AI", 0.0, 1.0, "%", Some(T::MachineLearning), "Slows the speed of adoption.";
    NationalizeAi, "Nationalize AI", "AI", 0.0, 1.0, "%", Some(T::MachineLearning), "Share of compute profits owned by the state.";
    Antitrust, "Antitrust", "Markets", 0.0, 1.0, "%", Some(T::JointStock), "Breaks up dominant firms and limits markups.";
    Regulation, "Business regulation", "Markets", 0.0, 1.0, "%", Some(T::Factory), "Safety, labor, pollution and lending rules. Costs some output, saves lives and limits credit booms.";
    PriceControls, "Price controls", "Markets", 0.0, 1.0, "%", Some(T::Law), "Holds prices down by law. Causes shortages.";
    StateOwnership, "State ownership", "Markets", 0.0, 1.0, "%", Some(T::Factory), "Share of industry run by the state. It takes the profits and is slower to improve.";
    NeuralAccess, "Public neural implants", "Markets", 0.0, 1.0, "%", Some(T::NeuralInterface), "Share of the cost of brain implants paid by the state.";
    Openness, "Trade openness", "Markets", 0.0, 1.0, "%", None, "How much foreign trade is allowed.";
    Immigration, "Immigration", "Markets", 0.0, 1.0, "%", None, "How open the borders are to migrants.";
    CentralBank, "Central bank power", "Money", 0.0, 1.0, "%", Some(T::CentralBank), "0 means no central bank. Higher values steer interest rates and lend to banks in a panic.";
    GoldStandard, "Gold standard", "Money", 0.0, 1.0, "%", Some(T::Currency), "How tightly money is tied to metal.";
    Qe, "Bond buying (QE)", "Money", 0.0, 0.2, "% GDP/yr", Some(T::CentralBank), "The central bank buys government bonds with new money.";
    DepositInsurance, "Deposit insurance", "Money", 0.0, 1.0, "%", Some(T::Banking), "Share of deposits guaranteed by the state. Stops bank runs.";
    InflationTarget, "Inflation target", "Money", 0.0, 0.15, "%", Some(T::Fiat), "What the central bank aims for.";
    BankCapital, "Bank capital rule", "Money", 0.03, 0.3, "%", Some(T::Banking), "Equity banks must hold per unit of loans.";
    Bailouts, "Bank bailouts", "Money", 0.0, 1.0, "%", Some(T::CentralBank), "Share of failed bank losses covered by the state.";
    MoneyFinance, "Money-financed deficits", "Money", 0.0, 1.0, "%", Some(T::CentralBank), "Share of deficits paid with new money.";
    StateFaith, "State church", "Faith and war", 0.0, 1.0, "%", None, "How far the state backs the main faith. It wins converts and slows the loss of faith.";
    FaithFreedom, "Freedom of faith", "Faith and war", 0.0, 1.0, "%", None, "Rights of people with another faith. Without them, minorities convert or rebel.";
    Alliances, "Willingness to ally", "Faith and war", 0.0, 1.0, "%", Some(T::Law), "How readily the nation signs alliances. They deter attacks, and pull it into other people's wars.";
    Aggression, "Aggression", "Faith and war", 0.0, 1.0, "%", None, "How readily it starts a war. 50% is normal and 0 means it never attacks.";
    Slavery, "Slavery", "Faith and war", 0.0, 1.0, "%", None, "How far the law allows it. Owners get part of the pay, captives are sold overseas, and schooling and calm suffer. 0 ends it within years.";
    ColonyRule, "Rule over colonies", "Faith and war", 0.0, 1.0, "%", Some(T::Navigation), "How hard overseas lands are squeezed. Brings income to the mother country, and takes schools and calm from the colony.";
    Zoning, "Zoning limits", "City rules", 0.0, 1.0, "%", Some(T::Fiat), "Share of what the market would build that local rules forbid: single-family zones, lot sizes, parking and height limits.";
    PermitTime, "Housing permit time", "City rules", 0.0, 3.0, "years", Some(T::Fiat), "Wait for a permit to build homes. Adds interest cost and slows supply.";
    RentControl, "Rent control", "City rules", 0.0, 1.0, "%", Some(T::Fiat), "Share of rentals with capped rents. Landlords sell or convert some of them.";
    PropertyTax, "Property tax", "City rules", 0.0, 0.04, "%", Some(T::Fiat), "Yearly tax on the value of homes. Lowers house prices.";
    SolarBans, "Local wind and solar bans", "City rules", 0.0, 1.0, "%", Some(T::Fiat), "Share of places that forbid large wind and solar farms.";
    Preemption, "State override of zoning", "State rules", 0.0, 1.0, "%", Some(T::Fiat), "How far the state limits what cities may forbid.";
    NuclearBan, "Nuclear moratorium", "State rules", 0.0, 1.0, "%", Some(T::Fiat), "Share of the country where states forbid new reactors.";
    Licensing, "Job licensing", "State rules", 0.0, 0.5, "%", Some(T::Fiat), "Share of workers who need a license for their trade.";
    NonCompetes, "Non-compete contracts", "State rules", 0.0, 1.0, "%", Some(T::Fiat), "How strictly states enforce contracts that stop workers from joining a rival.";
    CleanStandard, "Clean power standard", "State rules", 0.0, 1.0, "%", Some(T::Fiat), "How hard states push utilities toward wind and solar.";
    Childcare, "Child benefits and care", "State rules", 0.0, 0.03, "% GDP", Some(T::Fiat), "Public money for parents and childcare. Lets more parents work.";
    NuclearRules, "Nuclear licensing rules", "Federal rules", 0.0, 1.0, "%", Some(T::Fiat), "How strict and slow reactor approval is. 70% is the level of 2025.";
    Review, "Environmental review", "Federal rules", 0.0, 6.0, "years", Some(T::Fiat), "Typical wait for a federal environmental review. Delays power lines and plants.";
    MortgageHelp, "Mortgage tax break", "Federal rules", 0.0, 1.0, "%", Some(T::Fiat), "Tax relief for home loans. Mostly raises prices.";
    Pensions, "Social Security", "Federal rules", 0.0, 0.8, "% GDP/person", Some(T::Fiat), "Yearly pension for each person over 65.";
    PensionCut, "Cut pensions when the fund is empty", "Federal rules", 0.0, 1.0, "%", Some(T::Fiat), "The law says benefits fall by about a quarter once the fund runs out. 0 means Congress borrows instead.";
    ElderCare, "Medicare", "Federal rules", 0.0, 0.6, "% GDP/person", Some(T::Fiat), "Public health care for each person over 65.";
    Migrants, "Net migration", "Federal rules", -0.01, 0.02, "%/yr", Some(T::Fiat), "People who come less people who leave, per year, as a share of the population.";
    PayrollTax, "Payroll tax", "Tax rules", 0.0, 0.25, "%", Some(T::Fiat), "Social Security tax on wages, half from the employer. The money goes to the pension fund.";
    PayrollCap, "Payroll tax on high pay", "Tax rules", 0.0, 1.0, "%", Some(T::Fiat), "Share of the pay above the yearly limit that is taxed too. All of it raises about 0.5% of GDP.";
    TopTax, "Extra tax on top incomes", "Tax rules", -0.1, 0.4, "%", Some(T::Fiat), "Added to the income tax of owners, and in part to that of professionals.";
    DividendTax, "Extra tax on dividends and gains", "Tax rules", -0.2, 0.4, "%", Some(T::Fiat), "Added to the income tax on dividends.";
    EstateTax, "Estate tax", "Tax rules", 0.0, 1.0, "%", Some(T::Fiat), "Rate on large inheritances. Most estates owe nothing.";
    StateTaxBreak, "State tax deduction", "Tax rules", 0.0, 1.0, "%", Some(T::Fiat), "How much state and local tax people may deduct. Mostly helps high earners.";
    BuybackTax, "Tax on share buybacks", "Tax rules", 0.0, 0.1, "%", Some(T::Fiat), "Tax on shares a company buys back.";
    TradeTax, "Tax on financial trades", "Tax rules", 0.0, 0.005, "% of trade", Some(T::Fiat), "Small tax on each trade of shares and bonds.";
    MinimumTax, "Minimum tax on global profits", "Tax rules", 0.0, 1.0, "%", Some(T::Fiat), "Taxes profits that firms book in low-tax countries.";
    Expensing, "Write-offs for investment", "Tax rules", 0.0, 1.0, "%", Some(T::Fiat), "Share of new equipment that firms may deduct at once. 100% since the law of 2025.";
    ResearchCredit, "Research tax credit", "Tax rules", 0.0, 0.3, "%", Some(T::Fiat), "Tax credit on what firms spend on research.";
    TaxPolice, "Tax enforcement", "Tax rules", 0.0, 0.002, "% GDP", Some(T::Fiat), "Money for tax audits. Each dollar brings in several.";
    FuelTax, "Fuel tax", "Tax rules", 0.0, 3.0, "$ per gallon", Some(T::Fiat), "Federal and state tax on gasoline.";
    HealthTaxes, "Tobacco, alcohol and sugar taxes", "Tax rules", 0.0, 4.0, "x 2025", Some(T::Fiat), "Taxes meant to make people consume less.";
    LandValueTax, "Tax land, not buildings", "Tax rules", 0.0, 1.0, "%", Some(T::Fiat), "Shifts property tax from buildings to land, so that building is not punished.";
    EmptyHomeTax, "Tax on empty homes", "Tax rules", 0.0, 0.1, "%", Some(T::Fiat), "Yearly tax on homes nobody lives in.";
    RetirementAge, "Retirement age", "Pensions and safety net", 62.0, 75.0, "years", Some(T::Fiat), "Age for a full pension. Each year later cuts lifetime benefits by about 6.5%.";
    PensionGrowth, "Slower pension growth", "Pensions and safety net", 0.0, 1.0, "%", Some(T::Fiat), "100% ties new pensions to prices instead of wages, so they fall behind by about 0.9% a year.";
    FoodStamps, "Food stamps (SNAP)", "Pensions and safety net", 0.0, 0.02, "% GDP", Some(T::Fiat), "Help with groceries for people with low incomes.";
    WorkBonus, "Earned income credit", "Pensions and safety net", 0.0, 0.02, "% GDP", Some(T::Fiat), "Cash for low-wage workers. Studies disagree on how much it raises work.";
    Disability, "Disability benefits", "Pensions and safety net", 0.0, 0.02, "% GDP", Some(T::Fiat), "Cash for people who cannot work.";
    Veterans, "Veterans' benefits", "Pensions and safety net", 0.0, 0.02, "% GDP", Some(T::Fiat), "Payments to former soldiers.";
    BabyAccounts, "Savings account at birth", "Pensions and safety net", 0.0, 0.01, "% GDP", Some(T::Fiat), "The state buys shares for children in working families.";
    BenefitWeeks, "Weeks of unemployment benefit", "Pensions and safety net", 4.0, 100.0, "weeks", Some(T::Fiat), "How long benefits last. Longer benefits reach more of the jobless and slow the return to work a little.";
    WorkTests, "Work tests for aid", "Pensions and safety net", 0.0, 1.0, "%", Some(T::Fiat), "People must prove that they work to get food and health aid. Studies find almost no gain in work.";
    SoftCliffs, "Slower loss of aid as pay rises", "Pensions and safety net", 0.0, 1.0, "%", Some(T::Fiat), "Aid fades out slowly instead of ending at a limit.";
    RightToWork, "Right-to-work laws", "Work rules", 0.0, 1.0, "%", Some(T::Fiat), "Share of the country where workers may skip union dues.";
    Overtime, "Overtime pay for salaried staff", "Work rules", 0.0, 1.0, "%", Some(T::Fiat), "Share of salaried workers who must get overtime pay.";
    GigRules, "Gig workers count as employees", "Work rules", 0.0, 1.0, "%", Some(T::Fiat), "Drivers and couriers get employee rights. Seattle's pay floor did not raise monthly earnings.";
    PaidLeave, "Paid family leave", "Work rules", 0.0, 52.0, "weeks", Some(T::Fiat), "Average paid weeks for new parents. Studies find little effect on jobs.";
    SickLeave, "Paid sick leave", "Work rules", 0.0, 1.0, "%", Some(T::Fiat), "Share of workers who can stay home sick with pay.";
    WorkSafety, "Workplace safety rules", "Work rules", 0.0, 1.0, "%", Some(T::Fiat), "Inspections and limits on heat, dust and machines.";
    PrevailingWage, "Union-scale pay on public works", "Work rules", 0.0, 1.0, "%", Some(T::Fiat), "Public projects must pay local union wages. New York found 13% higher cost.";
    LayoffNotice, "Layoff notice and severance", "Work rules", 0.0, 12.0, "months", Some(T::Fiat), "Notice or pay that firms owe workers they let go.";
    WageInsurance, "Wage insurance", "Work rules", 0.0, 1.0, "%", Some(T::Fiat), "Tops up pay for people who lose a job and take a worse one. A US trial paid for itself.";
    WorkerBoards, "Workers on company boards", "Work rules", 0.0, 1.0, "%", Some(T::Fiat), "As in Germany. Studies there find small effects.";
    PublicInsurance, "Public insurance for all", "Health rules", 0.0, 1.0, "%", Some(T::Fiat), "The state takes over private premiums. At 100% it costs 6% of GDP and families stop paying the same amount.";
    MedicaidReach, "Medicaid reach", "Health rules", 0.0, 1.0, "%", Some(T::Fiat), "Share of the country where all poor adults are covered.";
    InsuranceAid, "Insurance subsidies", "Health rules", 0.0, 0.01, "% GDP", Some(T::Fiat), "Tax credits for people who buy their own health insurance.";
    DrugPrices, "State sets drug prices", "Health rules", 0.0, 1.0, "%", Some(T::Fiat), "Share of drugs with prices set by Medicare. Saves money and leads to a few fewer new drugs.";
    DrugApproval, "Fast drug approval", "Health rules", 0.0, 1.0, "%", Some(T::Fiat), "Quicker reviews reach patients sooner, and let more bad drugs through. The net effect is a guess.";
    NurseRights, "Nurses may treat alone", "Health rules", 0.0, 1.0, "%", Some(T::Fiat), "Share of the country where trained nurses work without a doctor's agreement.";
    HospitalPermits, "Permits to build hospitals", "Health rules", 0.0, 1.0, "%", Some(T::Fiat), "Share of the country where the state must approve new hospitals. Shields those that exist.";
    DoctorSlots, "Training places for doctors", "Health rules", 0.5, 2.0, "x 2025", Some(T::Fiat), "Paid places in hospitals that limit how many doctors there are.";
    MalpracticeCaps, "Caps on malpractice awards", "Health rules", 0.0, 1.0, "%", Some(T::Fiat), "Limits what courts award to patients.";
    PandemicPlan, "Pandemic readiness", "Health rules", 0.0, 0.005, "% GDP", Some(T::Fiat), "Vaccine plants, stockpiles and early warning.";
    VaccineRules, "Vaccine rules", "Health rules", 0.0, 1.0, "%", Some(T::Fiat), "How strictly schools and hospitals ask for vaccines.";
    AddictionCare, "Addiction treatment", "Health rules", 0.0, 0.005, "% GDP", Some(T::Fiat), "Clinics, medicine and prevention for drug users.";
    PreK, "Preschool and Head Start", "Schools and skills", 0.0, 0.01, "% GDP", Some(T::Fiat), "Public preschool. Parents can work now, and the children earn more later.";
    CollegeAid, "College aid", "Schools and skills", 0.0, 0.01, "% GDP", Some(T::Fiat), "Grants for students from families with low incomes.";
    DebtRelief, "Student debt relief", "Schools and skills", 0.0, 1.0, "%", Some(T::Fiat), "Share of $1.66 trillion in student loans that the state pays off over ten years.";
    SchoolVouchers, "Vouchers for private schools", "Schools and skills", 0.0, 1.0, "%", Some(T::Fiat), "Public money for private schooling. Studies of test scores point both ways, so no gain is assumed.";
    Apprentices, "Apprenticeships", "Schools and skills", 0.0, 0.005, "% GDP", Some(T::Fiat), "Paid training on the job, as in Germany and Switzerland.";
    AiTesting, "Safety tests for large AI models", "AI rules", 0.0, 1.0, "%", Some(T::MachineLearning), "Developers must test and report before release. California and New York have laws, Congress has none.";
    ComputeLimit, "Limit on AI training size", "AI rules", 0.0, 1.0, "%", Some(T::MachineLearning), "A ceiling on the largest training runs. 100% is close to a pause.";
    AiLiability, "AI makers pay for harm", "AI rules", 0.0, 1.0, "%", Some(T::MachineLearning), "How far courts can make AI firms pay for damage.";
    AiDecisions, "Limits on automated decisions", "AI rules", 0.0, 1.0, "%", Some(T::MachineLearning), "Checks on AI that picks who gets a job, a loan or care. Colorado starts in 2027.";
    HumanSignoff, "A human must sign off", "AI rules", 0.0, 1.0, "%", Some(T::MachineLearning), "Doctors, lawyers, teachers and officials must approve what AI does.";
    AiPatchwork, "Different AI rules in each state", "AI rules", 0.0, 1.0, "%", Some(T::MachineLearning), "0% means one national law that overrides the states.";
    AiCopyright, "AI firms pay for training data", "AI rules", 0.0, 1.0, "%", Some(T::MachineLearning), "Writers, artists and publishers must agree and be paid.";
    AiLabels, "Labels on AI content", "AI rules", 0.0, 1.0, "%", Some(T::MachineLearning), "Marks on AI text, images and calls. Makes fraud a little harder.";
    Privacy, "Data privacy law", "AI rules", 0.0, 1.0, "%", Some(T::MachineLearning), "Limits on collecting personal data. Europe's law cut venture deals by almost a fifth at first.";
    OpenModels, "Open AI models allowed", "AI rules", 0.0, 1.0, "%", Some(T::MachineLearning), "Whether anyone may publish the inner parts of a large model.";
    AiAntitrust, "Split up AI giants", "AI rules", 0.0, 1.0, "%", Some(T::MachineLearning), "Separates chips, clouds and models, and blocks mergers.";
    ChipControls, "Limits on chip exports", "AI rules", 0.0, 1.0, "%", Some(T::MachineLearning), "Bans sales of the best AI chips to rivals. Chip makers lose a market.";
    PublicCompute, "Public AI computers", "AI rules", 0.0, 0.01, "% GDP", Some(T::MachineLearning), "State-owned computing for universities and small firms.";
    AiSafetyMoney, "AI safety research", "AI rules", 0.0, 0.005, "% GDP", Some(T::MachineLearning), "Public money to find out how AI fails and how to stop it.";
    SelfDriving, "Self-driving vehicles allowed", "AI rules", 0.0, 1.0, "%", Some(T::MachineLearning), "Share of roads open to cars and trucks without a driver. A 2026 insurance institute study found 68% fewer crashes.";
    RobotRules, "Safety rules for robots at work", "AI rules", 0.0, 1.0, "%", Some(T::MachineLearning), "Fences, tests and permits for machines near people.";
    DataCenterLimits, "Limits on data centers", "AI rules", 0.0, 1.0, "%", Some(T::MachineLearning), "Share of the country where new sites are paused. Several states and over 100 towns had one in 2026.";
    DataCenterBreaks, "Data center tax breaks", "AI rules", 0.0, 0.003, "% GDP", Some(T::MachineLearning), "Sales tax that states give up. Virginia and Texas lose over $1 billion a year each.";
    DataCenterPays, "Data centers pay for the grid", "AI rules", 0.0, 1.0, "%", Some(T::MachineLearning), "Sites pay for the lines and plants they need, so that homes do not.";
    AiInGovernment, "AI in government offices", "AI rules", 0.0, 1.0, "%", Some(T::MachineLearning), "Agencies use AI for claims, forms and checks. Cheaper, with some wrong refusals.";
    FarmAid, "Farm subsidies", "Subsidies", 0.0, 0.01, "% GDP", Some(T::Fiat), "Payments to farmers. $30 billion in 2025 and about $47 billion in 2026.";
    EthanolRule, "Ethanol rule", "Subsidies", 0.0, 2.0, "x 2025", Some(T::Fiat), "Fuel must hold ethanol from corn. Raises the price of grain.";
    ChipAid, "Chip factory subsidies", "Subsidies", 0.0, 0.005, "% GDP", Some(T::Fiat), "Grants and tax credits for chip plants. Softens a war over Taiwan. Boston Fed: $136,000 to $190,000 for each job-year.";
    FactoryAid, "Factory subsidies", "Subsidies", 0.0, 0.02, "% GDP", Some(T::Fiat), "Tax credits and grants for other industry, such as batteries.";
    LocalDeals, "Deals to attract firms", "Subsidies", 0.0, 0.01, "% GDP", Some(T::Fiat), "Tax breaks that states and cities offer to single firms. Studies find no clear wider growth.";
    SmallFirmAid, "Small business help", "Subsidies", 0.0, 0.005, "% GDP", Some(T::Fiat), "Cheap loans and advice for new firms.";
    ExportAid, "Export credit", "Subsidies", 0.0, 0.005, "% GDP", Some(T::Fiat), "Cheap loans to foreign buyers of American machines.";
    FossilAid, "Oil, gas and coal tax breaks", "Subsidies", 0.0, 0.005, "% GDP", Some(T::Fiat), "Special write-offs for drillers and mines.";
    NuclearAid, "Nuclear loans and credits", "Subsidies", 0.0, 0.005, "% GDP", Some(T::Fiat), "Cheap loans and credits for reactors only. Lowers the cost per MWh.";
    CarAid, "Electric car credits", "Subsidies", 0.0, 0.005, "% GDP", Some(T::Fiat), "Cash for buyers of electric cars. The federal credit ended in September 2025.";
    Broadband, "Broadband subsidies", "Subsidies", 0.0, 0.005, "% GDP", Some(T::Fiat), "Fast internet for places that lack it.";
    Transit, "Public transport", "Subsidies", 0.0, 0.01, "% GDP", Some(T::Fiat), "Buses and trains beyond what fares pay.";
    BuyerAid, "Help for home buyers", "Subsidies", 0.0, 0.005, "% GDP", Some(T::Fiat), "Cash for down payments. Part of it ends up in prices.";
    RentAid, "Rent vouchers", "Subsidies", 0.0, 0.02, "% GDP", Some(T::Fiat), "Help with rent for poor families. One large study finds almost no effect on rents.";
    PublicHomes, "Public home building", "Subsidies", 0.0, 0.02, "% GDP", Some(T::Fiat), "Homes built or paid for by the state. Assumes half would have been built anyway.";
    StormDefense, "Flood and fire defenses", "Subsidies", 0.0, 0.005, "% GDP", Some(T::Fiat), "Sea walls, drains and fire breaks. A 2018 study found $6 saved for each dollar.";
    ForeignAid, "Foreign aid", "Subsidies", 0.0, 0.01, "% GDP", Some(T::Fiat), "Food, medicine and advice for other countries, mostly bought at home.";
    PlantCarbon, "Carbon limits on power plants", "Energy and pollution rules", 0.0, 1.0, "%", Some(T::Fiat), "Most limits were repealed in September 2026. Courts still have to decide.";
    AirRules, "Clean air rules", "Energy and pollution rules", 0.0, 1.0, "%", Some(T::Fiat), "Limits on soot, ozone and mercury. By far the largest health gain of any rule here.";
    WaterRules, "Clean water rules", "Energy and pollution rules", 0.0, 1.0, "%", Some(T::Fiat), "Limits on lead, farm runoff and chemicals.";
    CarRules, "Fuel economy rules", "Energy and pollution rules", 0.0, 1.0, "%", Some(T::Fiat), "Cars must use less fuel. Federal climate limits on cars ended in 2026.";
    ApplianceRules, "Efficiency rules for appliances", "Energy and pollution rules", 0.0, 1.0, "%", Some(T::Fiat), "Fridges, lamps and motors must use less power.";
    BuildingCodes, "Building energy and storm codes", "Energy and pollution rules", 0.0, 1.0, "%", Some(T::Fiat), "Stricter codes cost more now and save energy and storm damage later.";
    MethaneRules, "Methane rules", "Energy and pollution rules", 0.0, 1.0, "%", Some(T::Fiat), "Drillers must find and plug leaks.";
    Drilling, "Drilling on public land", "Energy and pollution rules", 0.0, 1.0, "%", Some(T::Fiat), "How much federal land and sea is open to drillers.";
    FrackingBan, "Ban on fracking", "Energy and pollution rules", 0.0, 1.0, "%", Some(T::Fiat), "Share of the country where fracking is not allowed.";
    GasExports, "Gas exports", "Energy and pollution rules", 0.0, 2.0, "x 2025", Some(T::Fiat), "More export terminals tie home prices to the world price.";
    SolarTariffs, "Tariffs on panels and batteries", "Energy and pollution rules", 0.0, 1.5, "%", Some(T::Fiat), "Duties on imported clean energy parts.";
    GridSiting, "Federal permits for power lines", "Energy and pollution rules", 0.0, 1.0, "%", Some(T::Fiat), "Washington can approve lines between states over local objections.";
    PowerMarkets, "Open power markets", "Energy and pollution rules", 0.0, 1.0, "%", Some(T::Fiat), "Share of the country where power plants compete instead of one utility owning all.";
    GridReserve, "Backup rules for the grid", "Energy and pollution rules", 0.0, 1.0, "%", Some(T::Fiat), "Spare plants and winter-proof equipment. Texas lacked both in 2021.";
    ImpactFees, "Fees on new homes", "Home rules", 0.0, 60.0, "$1000 a home", Some(T::Fiat), "What cities charge builders for roads, water and schools.";
    AffordableQuota, "Quota of cheap homes in new buildings", "Home rules", 0.0, 1.0, "%", Some(T::Fiat), "Builders must rent some homes below the market price.";
    FactoryHomes, "Factory-built homes allowed", "Home rules", 0.0, 1.0, "%", Some(T::Fiat), "Share of places where homes built in a factory may stand.";
    OfficeHomes, "Offices may become homes", "Home rules", 0.0, 1.0, "%", Some(T::Fiat), "Allows empty offices to be turned into apartments.";
    ShortRentals, "Limits on short rentals", "Home rules", 0.0, 1.0, "%", Some(T::Fiat), "Share of cities that restrict renting homes to tourists.";
    LandlordLimits, "Limits on corporate landlords", "Home rules", 0.0, 1.0, "%", Some(T::Fiat), "Large investors may not buy single homes. Prices ease, and there are fewer homes to rent.";
    EvictionRules, "Tenant protection", "Home rules", 0.0, 1.0, "%", Some(T::Fiat), "Makes evictions slower. Landlords ask a little more rent.";
    InsuranceCaps, "Caps on home insurance prices", "Home rules", 0.0, 1.0, "%", Some(T::Fiat), "Cheap insurance in risky places leads to more building there.";
    LoanLimits, "Limits on mortgages", "Credit rules", 0.0, 1.0, "%", Some(T::Fiat), "Down payment and income tests for borrowers.";
    LoanGuarantee, "State backing of mortgages", "Credit rules", 0.0, 1.0, "%", Some(T::Fiat), "Fannie Mae, Freddie Mac and FHA carry the risk of most home loans.";
    StressTests, "Bank stress tests", "Credit rules", 0.0, 1.0, "%", Some(T::Fiat), "Large banks must show that they would survive a slump.";
    ShadowRules, "Rules for private credit and crypto", "Credit rules", 0.0, 1.0, "%", Some(T::Fiat), "Bank-like firms outside banking law must hold capital too.";
    CardCap, "Cap on card interest", "Credit rules", 0.0, 1.0, "%", Some(T::Fiat), "Lower rates for those who still get a card, and fewer who do.";
    BankruptcyEase, "Easy bankruptcy", "Credit rules", 0.0, 1.0, "%", Some(T::Fiat), "People and firms can start over sooner. Lenders charge a little more.";
    DebtCeiling, "Debt ceiling fights", "Credit rules", 0.0, 1.0, "%", Some(T::Fiat), "Threats to stop paying the public debt raise its interest.";
    FedPressure, "Political pressure on the Fed", "Credit rules", 0.0, 1.0, "%", Some(T::Fiat), "Presidents push for low rates. People come to expect more inflation.";
    Retaliation, "Foreign retaliation", "Trade and border rules", 0.0, 1.0, "%", Some(T::Fiat), "Tariffs that other countries put on American goods. Farmers are hit first.";
    BuyAmerican, "Buy American rules", "Trade and border rules", 0.0, 1.0, "%", Some(T::Fiat), "Public projects must use American parts. Studies put the cost above $110,000 for each job.";
    ShippingRule, "American ships only (Jones Act)", "Trade and border rules", 0.0, 1.0, "%", Some(T::Fiat), "Goods between American ports must sail on American-built ships.";
    SkilledVisas, "Skilled share of migrants", "Trade and border rules", 0.0, 1.0, "%", Some(T::Fiat), "How many arrivals come for skilled work.";
    Deportations, "Deportations", "Trade and border rules", 0.0, 0.01, "% a year", Some(T::Fiat), "People removed each year, as a share of the population. 330,000 in fiscal 2025.";
    FarmVisas, "Farm worker visas", "Trade and border rules", 0.0, 1.0, "%", Some(T::Fiat), "How easily farms can hire seasonal workers from abroad.";
    LegalStatus, "Path to legal status", "Trade and border rules", 0.0, 1.0, "%", Some(T::Fiat), "Lets people without papers work legally and pay tax.";
    Patents, "Patent strength", "Business law", 0.0, 1.0, "%", Some(T::Fiat), "Longer and wider patents. Economists do not agree that this speeds up invention.";
    LawsuitLimits, "Limits on lawsuits", "Business law", 0.0, 1.0, "%", Some(T::Fiat), "Caps on damages. Firms save, and take a little less care.";
    RepairRight, "Right to repair", "Business law", 0.0, 1.0, "%", Some(T::Fiat), "Makers must sell parts and share manuals.";
    JunkFees, "Ban on hidden fees", "Business law", 0.0, 1.0, "%", Some(T::Fiat), "Prices must show all charges at first.";
    FirmReports, "Company reporting rules", "Business law", 0.0, 1.0, "%", Some(T::Fiat), "What firms must tell investors.";
    FirmPermits, "Time to open a business", "Business law", 0.0, 24.0, "months", Some(T::Fiat), "Wait for local permits and inspections.";
    Police, "Police", "Safety and justice", 0.0, 0.01, "% GDP", Some(T::Fiat), "Ten percent more officers go with about 7% fewer murders, give or take a lot.";
    Prisons, "People in prison and jail", "Safety and justice", 0.0, 1000.0, "per 100,000", Some(T::Fiat), "Fewer prisoners means more workers and lower costs, and perhaps some more crime.";
    DrugLaws, "Legal drug sales", "Safety and justice", 0.0, 1.0, "%", Some(T::Fiat), "Mostly cannabis. Brings in tax and fewer arrests.";
    GunRules, "Gun rules", "Safety and justice", 0.0, 1.0, "%", Some(T::Fiat), "Permits, storage and waiting times. Evidence is firm for a few laws only.";
    RoadSafety, "Road safety", "Safety and justice", 0.0, 1.0, "%", Some(T::Fiat), "Speed cameras, safer crossings and car standards. About 39,000 people die on the roads each year.";
    StateGrants, "Federal grants to states", "States and cities", 0.0, 0.08, "% GDP", Some(T::Fiat), "Money from Washington that states spend on Medicaid, schools and roads. States cover a cut with taxes and cuts of their own.";
    BalancedBudgets, "Balanced budget rules of states", "States and cities", 0.0, 1.0, "%", Some(T::Fiat), "Nearly every state must close a gap within the year, even in a recession. At zero they may borrow.";
    RainyFunds, "Rainy day funds", "States and cities", 0.0, 0.5, "% of budget", Some(T::Fiat), "Savings that states aim for. The median state held 12.8% of its spending in 2025.";
    GapByTax, "State gaps closed by taxes", "States and cities", 0.0, 1.0, "%", Some(T::Fiat), "The rest is closed by cutting schools, roads and health.";
    StateTax, "Change in state and city taxes", "States and cities", -0.03, 0.03, "% GDP", Some(T::Fiat), "All states and cities together, spent on schools, roads and health.";
    TaxTruce, "Limits on tax competition", "States and cities", 0.0, 1.0, "%", Some(T::Fiat), "States agree on lowest rates and stop paying firms to move.";
    StateMinWage, "State minimum wages", "States and cities", 0.0, 2.5, "x 2026 levels", Some(T::Fiat), "From $17.13 in Washington down to the federal $7.25 in much of the South.";
    StatePensions, "Paying into state pensions", "States and cities", 0.0, 2.0, "x 2025 level", Some(T::Fiat), "States owe their retired workers more than they have saved.";
    LawFights, "Congress must pass laws", "Politics", 0.0, 1.0, "%", Some(T::Fiat), "At zero every choice takes effect at once. Above zero federal changes wait for votes in Congress and may fail in court.";
    PartyAgenda, "Winners change the law", "Politics", 0.0, 1.0, "%", Some(T::Fiat), "At zero the law stays as it is. Above zero the party that holds Washington moves taxes, trade, climate and benefits its way.";
    CampaignLimits, "Limits on campaign money", "Politics", 0.0, 1.0, "%", Some(T::Fiat), "Less money from firms makes rules that cost them easier to pass.";
    Filibuster, "Senate filibuster", "Politics", 0.0, 1.0, "%", Some(T::Fiat), "Most laws need 60 of 100 senators. Budgets need 51.";
    ChildCredit, "Child tax credit", "Welfare", 0.0, 0.02, "% GDP", Some(T::Fiat), "Cash for families with children. Most studies find little loss of work.";
    EqualPay, "Equal pay enforcement", "Work rules", 0.0, 1.0, "%", Some(T::Fiat), "Pay reports, lawsuits and bans on asking for past pay.";
    StudentPayments, "Student loan payments", "Schools and skills", 0.0, 2.0, "x 2025 level", Some(T::Fiat), "How much of their income borrowers must pay on federal loans.";
    MedicareAge, "Age for Medicare", "Health rules", 0.0, 70.0, "years", Some(T::Fiat), "Zero covers everybody.";
    InsurerLimits, "Limits on insurer overhead", "Health rules", 0.0, 1.0, "%", Some(T::Fiat), "Insurers must spend 80% to 85% of premiums on care.";
    HospitalPrices, "Caps on hospital prices", "Health rules", 0.0, 1.0, "%", Some(T::Fiat), "At one, all insurers pay about what Medicare pays.";
    HospitalMergers, "Limits on hospital mergers", "Health rules", 0.0, 1.0, "%", Some(T::Fiat), "Merged hospitals charge more.";
    CoverageMandate, "Duty to have insurance", "Health rules", 0.0, 1.0, "%", Some(T::Fiat), "A fine for people without insurance. The federal one has been zero since 2019, but a few states have their own.";
    EmployerBreak, "Tax break for job insurance", "Health rules", 0.0, 1.0, "%", Some(T::Fiat), "Insurance through work is not taxed as pay.";
    TariffChina, "Extra tariff on China", "Trade and border rules", -0.3, 1.5, "%", Some(T::Fiat), "On top of the average import tariff and what applies already.";
    TariffEu, "Extra tariff on Europe", "Trade and border rules", -0.3, 1.5, "%", Some(T::Fiat), "On top of the average import tariff and what applies already.";
    TariffMexico, "Extra tariff on Mexico", "Trade and border rules", -0.3, 1.5, "%", Some(T::Fiat), "On top of the average import tariff and what applies already.";
    TariffCanada, "Extra tariff on Canada", "Trade and border rules", -0.3, 1.5, "%", Some(T::Fiat), "On top of the average import tariff and what applies already.";
    TariffJapan, "Extra tariff on Japan", "Trade and border rules", -0.3, 1.5, "%", Some(T::Fiat), "On top of the average import tariff and what applies already.";
    TariffRest, "Extra tariff on other countries", "Trade and border rules", -0.3, 1.5, "%", Some(T::Fiat), "On top of the average import tariff and what applies already.";
    NorthTrade, "Trade pact with Mexico and Canada", "Trade and border rules", 0.0, 1.0, "%", Some(T::Fiat), "Goods made under the pact cross without duty. Without it both neighbors pay and answer in kind.";
    MineralStock, "Mineral stockpile and mines", "Trade and border rules", 0.0, 0.002, "% GDP", Some(T::Fiat), "Cushions a stop of rare earth exports from China.";
    WaterRights, "Water cuts in the West", "Land, water and local law", 0.0, 1.0, "%", Some(T::Fiat), "Farms hold the oldest claims to the Colorado River. Cuts move water to cities and rivers.";
    FarmZoning, "Farmland protection", "Land, water and local law", 0.0, 1.0, "%", Some(T::Fiat), "Keeps homes and solar parks off farmland.";
    TribalLand, "Self-rule on tribal land", "Land, water and local law", 0.0, 1.0, "%", Some(T::Fiat), "Tribes decide on leases, energy and business without waiting for Washington.";
    Territories, "Equal benefits in the territories", "Land, water and local law", 0.0, 1.0, "%", Some(T::Fiat), "Puerto Rico and other islands get less Medicaid and no disability aid for the poor.";
    Gambling, "Legal gambling", "Land, water and local law", 0.0, 1.0, "%", Some(T::Fiat), "Casinos and sports betting. Brings in tax, and more households go broke.";
    NetNeutrality, "Net neutrality", "Land, water and local law", 0.0, 1.0, "%", Some(T::Fiat), "Networks may not charge sites for speed. Studies disagree about its effect on investment.";
    TipBreak, "No tax on tips and overtime", "Tax rules", 0.0, 2.0, "x 2025 level", Some(T::Fiat), "Deductions for tips, overtime, car loans and older people, from the tax law of 2025.";
    DeathGains, "Tax on gains at death", "Tax rules", 0.0, 1.0, "%", Some(T::Fiat), "Heirs pay no tax on what assets gained before they got them. At one the gain is taxed at death.";
    RoadTolls, "Tolls on crowded streets", "Tax rules", 0.0, 1.0, "%", Some(T::Fiat), "Share of large cities that charge drivers to enter the center. In New York traffic fell 11% in the first year.";
    SugarQuota, "Sugar and milk price supports", "Subsidies", 0.0, 2.0, "x 2025 level", Some(T::Fiat), "Import quotas and fixed prices that families pay for at the store.";
    DisasterAid, "Federal disaster aid", "Subsidies", 0.0, 3.0, "x 2025 level", Some(T::Fiat), "Pays most of the cost of rebuilding after storms and fires.";
    AirTraffic, "Airports and air traffic control", "Spending", 0.0, 0.004, "% GDP", Some(T::Fiat), "Controllers, radar and runways. Old equipment causes delays.";
    FreightWays, "Ports and freight rail", "Spending", 0.0, 0.004, "% GDP", Some(T::Fiat), "Public money for harbors, locks and rail.";
    CleanPipes, "Lead pipes and clean drinking water", "Spending", 0.0, 1.0, "%", Some(T::Fiat), "Share of the lead pipes and lasting chemicals that rules require to be removed. Officials expect gains far above the cost.";
    ParkingRules, "Parking required with new homes", "Home rules", 0.0, 1.0, "%", Some(T::Fiat), "Share of cities that make builders add parking. A Denver model finds 12.5% more apartments without it.";
    OneStair, "Apartment buildings with one stair", "Home rules", 0.0, 1.0, "%", Some(T::Fiat), "Allows small buildings with a single stair, as in most of Europe.";
    HomelessAid, "Homes and shelter for the homeless", "Home rules", 0.0, 0.003, "% GDP", Some(T::Fiat), "About 746,000 people had no home on a night in January 2025.";
    AutoSaving, "Automatic retirement saving", "Pensions and safety net", 0.0, 1.0, "%", Some(T::Fiat), "Share of jobs that sign workers up unless they say no. Studies find net saving rises by about 0.6% of pay.";
    LongCare, "Public care for the old at home", "Pensions and safety net", 0.0, 1.0, "%", Some(T::Fiat), "Public insurance for long-term care. Today families and Medicaid carry it.";
    FreshStart, "Clean records after prison", "Safety and justice", 0.0, 1.0, "%", Some(T::Fiat), "Clears old convictions, so that people can get jobs and licenses.";
    SchoolMeals, "Free school meals for all", "Schools and skills", 0.0, 1.0, "%", Some(T::Fiat), "Share of schools that feed every child. Meals for all would cost about $30 billion a year, against $19 billion now.";
    TeacherPay, "Raise for teachers", "Schools and skills", 0.0, 0.6, "%", Some(T::Fiat), "Better pay keeps good teachers. Gains show up when children start to work.";
    ForeignStudents, "Visas for foreign students", "Schools and skills", 0.0, 2.0, "x 2025 level", Some(T::Fiat), "Fees from abroad help pay for colleges, and many graduates stay.";
    SkillFee, "Fee on skilled work visas", "Trade and border rules", 0.0, 300.0, "$1,000", Some(T::Fiat), "What a company pays to hire a skilled worker from abroad.";
    ForeignOwners, "Checks on foreign investors", "Trade and border rules", 0.0, 1.0, "%", Some(T::Fiat), "Reviews of who buys land, chip makers and ports.";
    SmallParcels, "Small parcels free of tariff", "Trade and border rules", 0.0, 1.0, "%", Some(T::Fiat), "Packages under $800 came in without duty until August 2025.";
    PayPosting, "Pay shown in job ads", "Work rules", 0.0, 1.0, "%", Some(T::Fiat), "A growing group of states asks for it.";
    WorkerWatch, "Limits on watching workers", "Work rules", 0.0, 1.0, "%", Some(T::Fiat), "Rules for cameras, trackers and software that scores staff.";
    NationalService, "National service", "Work rules", 0.0, 1.0, "%", Some(T::Fiat), "Share of young adults who spend a year in the army, schools or care.";
    CardFees, "Limits on card fees for shops", "Credit rules", 0.0, 1.0, "%", Some(T::Fiat), "Shops pay banks about 2% of each card sale.";
    DigitalDollar, "Digital dollar", "Credit rules", 0.0, 1.0, "%", Some(T::Fiat), "Accounts at the central bank for everyone. Banks lose deposits, and payments get cheaper.";
    PlatformDuty, "Sites answer for what users post", "Internet and data", 0.0, 1.0, "%", Some(T::Fiat), "Today the law shields them.";
    KidsOnline, "Rules for children online", "Internet and data", 0.0, 1.0, "%", Some(T::Fiat), "Age checks and safer design for social media and AI companions.";
    CyberRules, "Rules for cyber security", "Internet and data", 0.0, 1.0, "%", Some(T::Fiat), "Standards for power grids, hospitals, banks and water.";
    AgentRules, "Rules for AI that acts alone", "AI rules", 0.0, 1.0, "%", Some(T::Fiat), "Who answers for AI agents that buy, sell and sign.";
    AiReports, "Duty to report AI accidents", "AI rules", 0.0, 1.0, "%", Some(T::Fiat), "Makers must tell officials within days when a system causes harm.";
    AiNotice, "Warning before AI layoffs", "AI rules", 0.0, 1.0, "%", Some(T::Fiat), "Firms must say when software replaces staff, and give notice.";
    AiArms, "Limits on AI in weapons", "AI rules", 0.0, 1.0, "%", Some(T::Fiat), "A person must decide on the use of force.";
    SafeBudget, "Budgets that renew themselves", "Politics", 0.0, 1.0, "%", Some(T::Fiat), "Ends government shutdowns. Old budgets continue until Congress agrees on a new one.";
    FairMaps, "Neutral election maps", "Politics", 0.0, 1.0, "%", Some(T::Fiat), "Commissions draw the districts, so more seats can change hands.";
    CourtTerms, "Fixed terms for top judges", "Politics", 0.0, 1.0, "%", Some(T::Fiat), "One seat opens every other year on schedule, not by chance.";
    NewStates, "Washington and Puerto Rico as states", "Politics", 0.0, 1.0, "%", Some(T::Fiat), "Adds four seats to the Senate.";
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum Gov {
    Tribe,
    Despotism,
    Feudal,
    Monarchy,
    Republic,
    Democracy,
    Authoritarian,
    Command,
}

impl Gov {
    pub const ALL: [Gov; 8] = [
        Gov::Tribe,
        Gov::Despotism,
        Gov::Feudal,
        Gov::Monarchy,
        Gov::Republic,
        Gov::Democracy,
        Gov::Authoritarian,
        Gov::Command,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Gov::Tribe => "Tribal council",
            Gov::Despotism => "Despotism",
            Gov::Feudal => "Feudal realm",
            Gov::Monarchy => "Monarchy",
            Gov::Republic => "Merchant republic",
            Gov::Democracy => "Democracy",
            Gov::Authoritarian => "Authoritarian state",
            Gov::Command => "Command economy",
        }
    }
    /// How strongly the state answers to ordinary people, 0 to 1.
    pub fn voice(self) -> f64 {
        [0.5, 0.05, 0.05, 0.12, 0.45, 0.9, 0.2, 0.35][self as usize]
    }
}
