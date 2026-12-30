//! World state. Everything here is plain data, cheap to clone for snapshots and easy to save.

use crate::map::Hex;
use crate::policy::{Gov, NP, P};
use crate::rng::Rng;
use crate::tech::{has, T};
use serde::{Deserialize, Serialize};

pub const NG: usize = 9;
pub const NW: usize = 4;
pub const NC: usize = 5;
pub const MAXN: usize = 24;
/// Folk belief, five organized faiths, and no religion.
pub const NRELIGION: usize = 7;

pub mod good {
    pub const FOOD: usize = 0;
    pub const WOOD: usize = 1;
    pub const METAL: usize = 2;
    pub const ENERGY: usize = 3;
    pub const MANUF: usize = 4;
    pub const MACHINE: usize = 5;
    pub const SERVICE: usize = 6;
    pub const KNOW: usize = 7;
    pub const COMPUTE: usize = 8;
}

pub const GOODS: [&str; NG] = [
    "Food",
    "Wood",
    "Metal",
    "Energy",
    "Manufactures",
    "Machinery",
    "Services",
    "Knowledge work",
    "Compute",
];
pub const CLASSES: [&str; NC] = ["Laborers", "Skilled", "Clerical", "Professional", "Owners"];

/// People in one region and occupation.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct Pop {
    pub n: f64,
    pub money: f64,
    /// Units in the national equity pool.
    pub equity: f64,
    /// Smoothed yearly money income for the whole group.
    pub income: f64,
    /// Income received this step.
    pub step_income: f64,
    /// Food eaten relative to need.
    pub food: f64,
    /// Real income relative to a bare subsistence basket.
    pub living: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Region {
    pub id: u16,
    pub owner: u8,
    pub name: String,
    pub hexes: Vec<u32>,
    pub neighbors: Vec<u16>,
    pub city: u32,
    pub coastal: bool,
    /// Farm labor the land can absorb before returns fall, in workers.
    pub land: f64,
    pub forest_max: f64,
    pub forest: f64,
    pub ore: f64,
    pub coal: f64,
    pub oil: f64,
    pub precious: f64,
    pub soil: f64,
    pub infra: f64,
    pub pop: [Pop; NC],
    pub wage: [f64; NW],
    pub employed: [f64; NW],
    pub labor: [f64; NW],
    /// Workers by sector, last step.
    pub sector_labor: [f64; NG],
    pub literacy: f64,
    pub unrest: f64,
    pub harvest: f64,
    pub drought: f64,
    pub plague: f64,
    pub immunity: f64,
    /// Share of hexes controlled by an enemy.
    pub occupied: f64,
    pub culture: [f32; MAXN],
    pub religion: [f32; NRELIGION],
    pub natives: f64,
    /// Ruled from overseas, for the good of another country.
    pub colony: bool,
    /// Share of laborers who are enslaved.
    pub enslaved: f64,
}

impl Region {
    pub fn people(&self) -> f64 {
        self.pop.iter().map(|p| p.n).sum()
    }
    pub fn unemployment(&self) -> f64 {
        let l: f64 = self.labor.iter().sum();
        1.0 - self.employed.iter().sum::<f64>() / l.max(1.0)
    }
    /// Share of goods that survive transport to the national market.
    pub fn transport(&self, tech: f64) -> f64 {
        1.0 - 0.45 / (1.0 + self.infra * 2.0 + tech)
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Firm {
    pub region: u16,
    pub sector: u8,
    pub bank: u8,
    pub capital: f64,
    pub labor: f64,
    pub inventory: f64,
    pub cash: f64,
    pub loan: f64,
    /// Firm-specific productivity.
    pub quality: f64,
    /// Smoothed yearly return on capital.
    pub profit_rate: f64,
    pub age: f64,
    pub output: f64,
    pub cost: f64,
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct Bank {
    pub equity: f64,
    pub bonds: f64,
    pub loans: f64,
}

/// The ten largest values seen.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct Top([f64; 10]);

impl Top {
    pub fn add(&mut self, x: f64) {
        if x > self.0[9] {
            let at = self.0.iter().position(|t| x > *t).unwrap_or(9);
            self.0[at..].rotate_right(1);
            self.0[at] = x;
        }
    }
    pub fn sum(&self) -> f64 {
        self.0.iter().sum()
    }
}

/// Totals over all firms, updated once per step so that nobody has to visit them again.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct Tally {
    /// Yearly output by sector.
    pub output: [f64; NG],
    pub cash: f64,
    pub loans: f64,
    pub capital: f64,
    /// Value of the output of the largest firms.
    pub top: Top,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Nation {
    pub id: u8,
    pub alive: bool,
    pub name: String,
    pub gov: Gov,
    pub capital: u16,
    pub rng: Rng,

    pub tech: u64,
    /// Progress beyond the listed tree.
    pub frontier: f64,
    pub researching: Option<u8>,
    pub progress: f64,

    pub price: [f64; NG],
    pub fill: [f64; NG],
    pub price_index: f64,
    /// Price of everything produced, for real GDP. Follows the consumer index in the long run.
    pub deflator: f64,
    pub inflation: f64,
    /// Yearly pay rise that people have come to expect.
    pub pay_trend: f64,
    pub policy_rate: f64,
    /// Real output one step ago and its usual yearly growth, as the central bank sees them.
    pub seen_output: f64,
    pub usual_growth: f64,
    pub exchange: f64,

    pub firms: Vec<Firm>,
    pub tally: Tally,
    pub banks: Vec<Bank>,
    pub panic: f64,
    /// Confidence of households and firms. 1 is normal.
    pub mood: f64,
    /// Unemployment people have come to see as normal.
    pub usual_jobless: f64,
    /// Share of workers who have been out of work so long that employers pass them over.
    pub scarred: f64,
    /// Caution left behind by banking crises, 0 to 1. It fades over years.
    pub wary: f64,
    /// Real interest rate as borrowers feel it, about a year behind.
    pub felt_rate: f64,
    /// Mortgages and consumer loans by class, owed to banks.
    pub home_debt: [f64; NC],
    /// House prices relative to incomes. 1 is the long-run norm.
    pub house_price: f64,
    /// Yearly growth of `house_price`.
    pub house_trend: f64,
    /// Share of energy from sun and wind.
    pub clean: f64,
    /// Share of each class with a brain implant.
    pub implants: [f64; NC],
    /// Cut in death rates from slower aging.
    pub long_life: f64,
    /// Metal supply from space, next to a normal mining region.
    pub space_ore: f64,
    /// Recent share of output that found a buyer, by sector.
    pub busy: [f64; NG],
    /// Loans outstanding when the central bank last looked.
    pub credit_seen: f64,
    /// States, cities and their rules, for a nation modeled in that detail.
    pub local: Option<Box<crate::local::Local>>,
    /// What laws, programs and subsidies do now.
    pub rules: crate::rules::Effects,
    /// Temporary disturbances now in force.
    pub shocks: Vec<Shock>,

    /// Hours that machines run in each sector, 1 = usual. They follow staffing in the short run.
    pub shifts: [f64; NG],
    /// Output per worker as people remember it, which trails the present by about five years.
    pub past_output: f64,
    /// How far idle savings hold back new saving, 0 to 1. Habits follow the pool over years.
    pub glut: f64,
    /// Household savings waiting to be invested.
    pub pool: f64,
    pub importer_cash: f64,
    pub treasury: f64,
    pub debt_public: f64,
    pub debt_central: f64,
    pub missed_interest: bool,
    pub base_money: f64,
    pub fund_equity: f64,
    pub import_stock: [f64; NG],
    /// Productivity from foreign parts, tools and rivals, less what an autocracy loses. 1 is a
    /// democracy without trade.
    pub variety: f64,

    pub policy: Vec<f64>,
    pub overrides: Vec<Option<f64>>,
    /// What the real government did, in replays of history.
    pub scripted: Vec<Option<f64>>,
    pub gov_age: f64,
    pub legitimacy: f64,
    pub leader: crate::turmoil::Leader,
    /// Bit set of allies.
    pub pacts: u32,
    pub guess: crate::guess::Guesses,
    /// Pressure from a hostile rival of equal strength, 0 to 1.
    pub spur: f64,
    /// Medicine learned from other nations, in the units of [`crate::empire::cures`].
    pub cures: f64,
    /// How far owners weaken laws that cost them, 0 to 1.
    pub lobby: f64,
    /// Main faith, as an index into the religions. 0 means none has the upper hand.
    pub faith: u8,
    /// How devout the followers of that faith are, 0 to 1, and how much it favors schooling.
    pub zeal: f64,
    pub learning: f64,
    /// Size of a speculative craze, 0 to 1.
    pub hype: f64,
    /// Swings of confidence without a cause.
    pub nerves: f64,

    /// Share of human tasks done by AI, by sector and occupation.
    pub automation: [[f64; NW]; NG],
    /// New human tasks created in response.
    pub new_tasks: [[f64; NW]; NG],
    pub ai_mind: f64,
    pub ai_body: f64,

    pub known: Vec<u64>,
    /// Unknown hexes next to known ones. May hold entries that have since become known.
    pub edge: Vec<u32>,
    pub edge_seen: Vec<u64>,
    pub contact: [bool; MAXN],
    pub relations: [f64; MAXN],
    pub soldiers: f64,
    pub equipment: f64,
    pub exhaustion: f64,

    /// Prices used when orders were placed this step.
    pub plan_price: [f64; NG],
    pub share_price: f64,
    /// Average capital per worker by sector.
    pub intensity: [f64; NG],
    pub typical_capital: f64,
    /// Multiplier on normal tax rates that the government uses to balance its budget.
    pub tax_effort: f64,
    pub effort_lag: f64,
    #[serde(skip)]
    pub log: Vec<(EventKind, String)>,

    pub flows: Flows,
    pub stats: Vec<f32>,
}

/// Yearly flows, smoothed, used by governments and statistics.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Flows {
    /// Output at the prices of the moment it was made, in units of the price index.
    pub real_gdp: f64,
    pub gdp: f64,
    pub revenue: f64,
    pub spending: f64,
    /// Money the state took in and paid out during this step.
    pub taken: f64,
    pub spent: f64,
    pub wages: f64,
    pub profits: f64,
    pub exports: f64,
    pub imports: f64,
    pub sector: [f64; NG],
    pub emissions: f64,
    pub education: f64,
    pub research: f64,
    pub health: f64,
    pub retraining: f64,
    pub defaults: f64,
    pub investment: f64,
    /// Homes and other lasting things households buy.
    pub building: f64,
    pub failures: f64,
    /// What the government would like to spend per year.
    pub wanted: f64,
    /// People without work or land to live on.
    pub jobless: f64,
    /// Births and deaths per person per year.
    pub births: f64,
    pub deaths: f64,
}

impl Flows {
    /// Removes a share of the economy's size, for land that changes hands, and returns it.
    pub fn split(&mut self, share: f64) -> Flows {
        let mut part = Flows::default();
        for (mine, out) in self.sizes().into_iter().zip(part.sizes()) {
            *out = *mine * share;
            *mine -= *out;
        }
        part
    }

    /// Adds a part taken from another nation. `fx` converts its money.
    pub fn absorb(&mut self, part: &Flows, fx: f64) {
        let mut sizes = part.clone();
        for (mine, x) in self.sizes().into_iter().zip(sizes.sizes()) {
            *mine += *x * fx;
        }
        self.real_gdp += part.real_gdp * (1.0 - fx);
    }

    fn sizes(&mut self) -> [&mut f64; 10] {
        [
            &mut self.gdp,
            &mut self.real_gdp,
            &mut self.revenue,
            &mut self.spending,
            &mut self.wanted,
            &mut self.wages,
            &mut self.investment,
            &mut self.building,
            &mut self.exports,
            &mut self.imports,
        ]
    }
}

impl Nation {
    pub fn p(&self, p: P) -> f64 {
        self.policy[p as usize]
    }
    /// Whether new money can be made at will instead of being tied to metal.
    pub fn fiat(&self) -> bool {
        let gold = self.p(P::GoldStandard);
        gold < 0.5 && (has(self.tech, T::Fiat) || has(self.tech, T::CentralBank))
    }
    pub fn debt(&self) -> f64 {
        self.debt_public + self.debt_central + self.banks.iter().map(|b| b.bonds).sum::<f64>()
    }
    /// Counts the firms again after they changed hands.
    pub fn recount(&mut self) {
        let mut t = Tally::default();
        for f in &self.firms {
            t.output[f.sector as usize] += f.output;
            t.cash += f.cash;
            t.loans += f.loan;
            t.capital += f.capital;
            t.top.add(f.output * self.price[f.sector as usize]);
        }
        self.tally = t;
    }
    /// Money held by everyone except banks.
    pub fn money(&self, regions: &[Region]) -> f64 {
        self.money_with(regions, self.firms.iter().map(|f| f.cash).sum::<f64>())
    }
    /// The same when the cash of all firms is known already.
    pub fn money_with(&self, regions: &[Region], firms: f64) -> f64 {
        let pops: f64 = regions
            .iter()
            .filter(|r| r.owner == self.id)
            .flat_map(|r| r.pop.iter())
            .map(|p| p.money)
            .sum();
        pops + firms + self.pool + self.importer_cash + self.treasury
    }
    /// Money that should exist given base money and bank balance sheets.
    pub fn money_issued(&self) -> f64 {
        self.money_issued_with(self.firms.iter().map(|f| f.loan).sum::<f64>())
    }
    /// The same when the loans of all firms are known already.
    pub fn money_issued_with(&self, loans: f64) -> f64 {
        self.base_money
            + loans
            + self.home_debt.iter().sum::<f64>()
            + self.banks.iter().map(|b| b.bonds - b.equity).sum::<f64>()
    }
    pub fn knows_hex(&self, i: usize) -> bool {
        self.known[i / 64] >> (i % 64) & 1 == 1
    }
    pub fn reveal(&mut self, i: usize, w: usize, h: usize) {
        self.known[i / 64] |= 1 << (i % 64);
        for j in crate::map::neighbors(i, w, h) {
            let bit = 1 << (j % 64);
            if (self.known[j / 64] | self.edge_seen[j / 64]) & bit == 0 {
                self.edge_seen[j / 64] |= bit;
                self.edge.push(j as u32);
            }
        }
    }
    pub fn empty_policies() -> (Vec<f64>, Vec<Option<f64>>) {
        (crate::rules::neutral_policies(), vec![None; NP])
    }
}

/// A disturbance from outside the model, such as a crash, an embargo or a pandemic.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Shock {
    pub kind: ShockKind,
    pub size: f64,
    /// Years it lasts. Its strength fades evenly to zero over that time.
    pub years: f64,
    pub age: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShockKind {
    /// Lowers confidence, as after a stock market crash.
    Confidence,
    /// Share of all loans that turn out to be bad.
    BankLosses,
    /// Raises the cost of producing energy by this share.
    Energy,
    /// Keeps this share of people from working and shopping.
    Pandemic,
    /// Yearly rate at which house prices are pushed down.
    Housing,
    /// Share of harvests lost.
    Harvest,
    /// Yearly rate at which base money shrinks.
    TightMoney,
    /// Share of output lost to damage or disorder.
    Output,
}

impl ShockKind {
    pub const ALL: [(ShockKind, &'static str, f64, f64); 8] = [
        (ShockKind::Confidence, "Market crash", 0.5, 2.0),
        (ShockKind::BankLosses, "Bank losses", 0.08, 2.0),
        (ShockKind::Energy, "Energy crisis", 1.0, 2.0),
        (ShockKind::Pandemic, "Pandemic", 0.15, 1.5),
        (ShockKind::Housing, "Housing bust", 0.15, 2.0),
        (ShockKind::Harvest, "Harvest failure", 0.3, 1.0),
        (ShockKind::TightMoney, "Tight money", 0.1, 2.0),
        (ShockKind::Output, "Natural disaster", 0.05, 1.0),
    ];
    pub fn name(self) -> &'static str {
        Self::ALL.iter().find(|x| x.0 == self).map_or("", |x| x.1)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct War {
    pub attacker: u8,
    pub defender: u8,
    pub start: f64,
    pub cause: WarCause,
    pub deaths: f64,
    /// The [`crate::turmoil::Conflict`] it belongs to.
    pub conflict: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum WarCause {
    Resources,
    Territory,
    Rivalry,
    Faith,
    /// Joined to help an ally.
    Alliance,
    /// A stronger power looking for colonies.
    Empire,
}

impl WarCause {
    pub fn name(self) -> &'static str {
        match self {
            WarCause::Resources => "resources",
            WarCause::Territory => "territory",
            WarCause::Rivalry => "rivalry",
            WarCause::Faith => "faith",
            WarCause::Alliance => "alliance",
            WarCause::Empire => "empire",
        }
    }
    pub fn why(self) -> &'static str {
        match self {
            WarCause::Resources => "over resources",
            WarCause::Territory => "over territory",
            WarCause::Rivalry => "after a long rivalry",
            WarCause::Faith => "over faith",
            WarCause::Alliance => "to help an ally",
            WarCause::Empire => "to win colonies",
        }
    }
}

/// Settings for how AI develops. All are multipliers around 1 unless noted.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct AiParams {
    /// Speed of progress on cognitive tasks.
    pub mind_speed: f64,
    /// Speed of progress on physical tasks.
    pub body_speed: f64,
    /// Highest share of tasks AI can ever do, 0 to 1.
    pub ceiling: f64,
    pub adoption: f64,
    pub compute_cost: f64,
    pub energy_use: f64,
    /// How strongly automation creates new human tasks. 0 means none.
    pub new_jobs: f64,
    /// Share of compute profits going to owners only, 0 to 1. The rest follows shareholding.
    pub concentration: f64,
    /// Share of what automated work earns that stays with owners, 0 to 1. Competition passes the
    /// rest on in lower prices and higher pay.
    pub capture: f64,
}

/// In task-based theory a task done by a machine earns its income for the owner of the machine.
const CAPTURE: f64 = 1.0;

impl Default for AiParams {
    fn default() -> Self {
        Self::PRESETS[1].1
    }
}

impl AiParams {
    pub const FIELDS: [(&'static str, f64, f64); 9] = [
        ("Cognitive AI speed", 0.0, 4.0),
        ("Robotics speed", 0.0, 4.0),
        ("Capability ceiling", 0.0, 1.0),
        ("Adoption speed", 0.0, 4.0),
        ("Compute cost", 0.2, 5.0),
        ("Energy use", 0.2, 5.0),
        ("New job creation", 0.0, 2.0),
        ("Ownership concentration", 0.0, 1.0),
        ("Gains kept by owners", 0.0, 1.0),
    ];
    pub const PRESETS: [(&'static str, AiParams); 5] = [
        (
            "No AI progress",
            AiParams::of([0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0, 0.5]),
        ),
        (
            "Gradual helper",
            AiParams::of([0.7, 0.4, 0.55, 0.7, 1.0, 1.0, 1.0, 0.5]),
        ),
        (
            "Office work replaced",
            AiParams::of([1.8, 0.3, 0.95, 1.8, 0.7, 1.0, 0.3, 0.7]),
        ),
        (
            "Office and physical work",
            AiParams::of([2.0, 1.8, 0.97, 2.0, 0.6, 1.0, 0.2, 0.8]),
        ),
        (
            "Expensive, power hungry AI",
            AiParams::of([1.2, 0.5, 0.85, 1.0, 3.0, 4.0, 0.6, 0.7]),
        ),
    ];
    pub(crate) const fn of(v: [f64; 8]) -> Self {
        Self {
            mind_speed: v[0],
            body_speed: v[1],
            ceiling: v[2],
            adoption: v[3],
            compute_cost: v[4],
            energy_use: v[5],
            new_jobs: v[6],
            concentration: v[7],
            capture: CAPTURE,
        }
    }
    pub fn field(&mut self, i: usize) -> &mut f64 {
        match i {
            0 => &mut self.mind_speed,
            1 => &mut self.body_speed,
            2 => &mut self.ceiling,
            3 => &mut self.adoption,
            4 => &mut self.compute_cost,
            5 => &mut self.energy_use,
            6 => &mut self.new_jobs,
            7 => &mut self.concentration,
            _ => &mut self.capture,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EventKind {
    Tech,
    War,
    Politics,
    Disaster,
    Finance,
    Explore,
    Player,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Event {
    pub year: f64,
    pub nation: u8,
    pub kind: EventKind,
    pub text: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Culture {
    pub name: String,
    pub thrift: f64,
    pub openness: f64,
    pub tradition: f64,
    pub militarism: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct World {
    pub width: usize,
    pub height: usize,
    pub year: f64,
    pub hexes: Vec<Hex>,
    pub regions: Vec<Region>,
    pub nations: Vec<Nation>,
    pub cultures: Vec<Culture>,
    pub religions: Vec<String>,
    pub wars: Vec<War>,
    /// Goods flowing between nations per year: `[from][to][good]`, flattened.
    pub trade: Vec<f64>,
    pub ai: AiParams,
    pub ai_mind: f64,
    pub ai_body: f64,
    /// Atmospheric CO2 above the pre-industrial level, in ppm.
    pub co2: f64,
    pub warming: f64,
    pub max_firms: usize,
    pub rng: Rng,
    /// Technology held fixed, used while settling an advanced start.
    pub frozen: bool,
    pub history: Option<crate::history::History>,
    pub chaos: crate::turmoil::Chaos,
    pub turmoil: crate::turmoil::Turmoil,
    pub future: crate::future::FutureParams,
    pub frontier: crate::future::Frontier,
    #[serde(skip)]
    pub events: Vec<Event>,
    /// Trades agreed this step: from, to, good, quantity.
    #[serde(skip)]
    pub scratch: Vec<(u8, u8, u8, f64)>,
    /// Empty lists reused every step.
    #[serde(skip)]
    pub groups: Vec<Vec<Region>>,
}

/// Step inputs shared by all nations.
pub struct Ctx {
    pub year: f64,
    pub dt: f64,
    pub ai: AiParams,
    pub warming: f64,
    pub future: crate::future::FutureParams,
    pub frontier: crate::future::Frontier,
    pub frozen: bool,
    /// Whether the world makes its own history.
    pub wild: bool,
    /// How large a simulated firm is next to a real one. With fewer firms each stands for several.
    pub firm_size: f64,
    /// Firms each nation may have.
    pub quota: [usize; MAXN],
}

pub fn trade_ix(from: usize, to: usize, g: usize) -> usize {
    (from * MAXN + to) * NG + g
}

/// Exponential smoothing weight for a step of `dt` years with the given speed per year.
pub fn ease(speed: f64, dt: f64) -> f64 {
    1.0 - (-speed * dt).exp()
}
