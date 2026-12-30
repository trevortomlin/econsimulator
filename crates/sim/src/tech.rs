//! Technology tree. Costs are in idea points; see `research` in `society.rs` for how they accrue.

use crate::types::good::*;

pub struct TechDef {
    pub name: &'static str,
    pub era: u8,
    pub cost: f64,
    pub needs: &'static [T],
    /// Multipliers on sector productivity.
    pub boosts: &'static [(usize, f64)],
    pub note: &'static str,
}

pub const ERAS: [&str; 7] = [
    "Ancient",
    "Classical",
    "Medieval",
    "Early Modern",
    "Industrial",
    "Modern",
    "AI Era",
];

macro_rules! techs {
    ($($id:ident, $name:expr, $era:expr, $cost:expr, [$($need:ident),*], [$($g:ident * $b:expr),*], $note:expr;)*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        #[repr(usize)]
        pub enum T { $($id),* }
        pub const TECHS: &[TechDef] = &[$(TechDef {
            name: $name, era: $era, cost: $cost, needs: &[$(T::$need),*],
            boosts: &[$(($g, $b)),*], note: $note,
        }),*];
        pub const ALL: &[T] = &[$(T::$id),*];
    };
}

techs! {
    Pottery, "Pottery", 0, 64.0, [], [FOOD*1.12, MANUF*1.15], "Food storage and trade crafts.";
    Husbandry, "Animal Husbandry", 0, 80.0, [], [FOOD*1.2], "Draft animals and manure. Livestock also brings disease.";
    Masonry, "Masonry", 0, 80.0, [Pottery], [MACHINE*1.15], "Permanent buildings and walls.";
    Bronze, "Bronze Working", 0, 97.0, [Pottery], [MACHINE*1.15, MANUF*1.05], "Opens mining.";
    Wheel, "The Wheel", 0, 97.0, [Husbandry], [FOOD*1.08], "Cheaper land transport.";
    Irrigation, "Irrigation", 0, 113.0, [Pottery], [FOOD*1.22], "Raises yields and lowers drought damage.";
    Writing, "Writing", 0, 113.0, [Pottery], [], "Opens clerical and professional work. Better tax collection.";
    Sailing, "Sailing", 0, 97.0, [Pottery], [], "Coastal exploration and sea trade.";
    Currency, "Currency", 1, 166.0, [Bronze, Writing], [SERVICE*1.15], "Coinage replaces barter and commodity credit.";
    Iron, "Iron Working", 1, 166.0, [Bronze], [FOOD*1.18, METAL*1.4, MACHINE*1.25], "Cheap tools and weapons.";
    Mathematics, "Mathematics", 1, 166.0, [Writing], [MACHINE*1.08, KNOW*1.15], "Surveying and engineering.";
    Law, "Law and Civil Service", 1, 188.0, [Writing], [SERVICE*1.08], "Stronger states and more trust in trade.";
    Engineering, "Engineering", 1, 188.0, [Mathematics, Iron], [MACHINE*1.12], "Roads, aqueducts and bridges.";
    Plough, "Heavy Plough", 2, 120.0, [Iron], [FOOD*1.18], "Opens heavy soils.";
    Guilds, "Guilds", 2, 135.0, [Currency, Law], [MANUF*1.25, SERVICE*1.1], "Organized skilled crafts.";
    Compass, "Compass", 2, 120.0, [Sailing, Mathematics], [], "Ocean exploration.";
    Gunpowder, "Gunpowder", 2, 148.0, [Iron, Engineering], [METAL*1.1], "Changes warfare and breaks feudal power.";
    Banking, "Banking", 2, 148.0, [Guilds], [SERVICE*1.08], "Banks create credit. So do banking crises.";
    Printing, "Printing Press", 3, 175.0, [Guilds, Mathematics], [KNOW*1.4], "Literacy spreads and research speeds up.";
    Navigation, "Ocean Navigation", 3, 175.0, [Compass], [], "Global trade routes and colonies.";
    JointStock, "Joint-Stock Company", 3, 188.0, [Banking, Navigation], [SERVICE*1.1], "Bigger firms and government bond markets.";
    Science, "Scientific Method", 3, 229.0, [Printing], [KNOW*1.25], "Research becomes systematic.";
    CropRotation, "Agricultural Revolution", 3, 215.0, [Plough], [FOOD*1.35], "Crop rotation and enclosure. Peasants become wage workers.";
    Steam, "Steam Power", 4, 110.0, [Science, JointStock], [MANUF*1.6, MACHINE*1.6, METAL*1.6, WOOD*1.3], "Opens coal energy. Starts industrialization.";
    Factory, "Factory System", 4, 120.0, [Steam], [MANUF*1.7, MACHINE*1.2], "Mass wage labor in cities.";
    Railways, "Railways", 4, 130.0, [Steam], [ENERGY*1.1], "Large drop in transport cost.";
    Steel, "Steelmaking", 4, 140.0, [Steam], [METAL*1.8, MACHINE*1.35], "Cheap steel.";
    GermTheory, "Germ Theory", 4, 140.0, [Science], [], "Sanitation and vaccines. Death rates fall.";
    Fertilizer, "Chemical Fertilizer", 4, 160.0, [Science, Steel], [FOOD*1.6], "Breaks the old soil limit.";
    CentralBank, "Central Banking", 4, 150.0, [JointStock], [], "Lender of last resort and interest rate policy.";
    Electricity, "Electricity", 4, 190.0, [Steel], [ENERGY*1.5, MANUF*1.35, MACHINE*1.25, METAL*1.2, SERVICE*1.1], "Electric motors and light.";
    Combustion, "Internal Combustion", 5, 315.0, [Steel], [ENERGY*1.4, FOOD*1.7, SERVICE*1.12, WOOD*1.5, METAL*1.2], "Opens oil. Tractors and trucks.";
    MassProduction, "Mass Production", 5, 360.0, [Electricity, Factory], [MANUF*1.7, MACHINE*1.6], "Assembly lines.";
    Radio, "Telecommunications", 5, 345.0, [Electricity], [KNOW*1.35, SERVICE*1.15], "Services can be traded over distance.";
    Antibiotics, "Antibiotics", 5, 375.0, [GermTheory], [], "Infectious disease stops being the main killer.";
    Fiat, "Fiat Money", 5, 390.0, [CentralBank], [], "Money is no longer tied to metal. Exchange rates float.";
    Nuclear, "Nuclear Power", 5, 525.0, [Electricity, Combustion], [ENERGY*1.25], "Low-carbon energy and nuclear deterrence.";
    GreenRev, "Green Revolution", 5, 488.0, [Fertilizer, Combustion], [FOOD*1.7], "High-yield crops.";
    Container, "Container Shipping", 5, 488.0, [Combustion], [SERVICE*1.08], "Trade costs collapse.";
    Computers, "Computers", 5, 638.0, [Radio, MassProduction], [KNOW*1.5, MANUF*1.25, MACHINE*1.35, SERVICE*1.08], "Clerical work starts to shrink.";
    Internet, "Internet", 5, 750.0, [Computers], [KNOW*1.4, SERVICE*1.12, COMPUTE*1.5], "Knowledge moves at almost no cost.";
    Renewables, "Renewable Energy", 5, 750.0, [Computers], [ENERGY*1.25], "Energy without fuel deposits.";
    MachineLearning, "Machine Learning", 6, 1200.0, [Internet], [COMPUTE*2.0], "AI capability starts to grow. Opens the compute sector.";
    Robotics, "Advanced Robotics", 6, 2000.0, [MachineLearning], [MANUF*1.2, MACHINE*1.2, FOOD*1.2], "Automation reaches physical work.";
    Storage, "Grid Storage", 6, 1400.0, [Renewables], [ENERGY*1.05], "Batteries let clean power carry most of the grid.";
    ReusableRockets, "Reusable Rockets", 6, 1500.0, [Internet], [KNOW*1.03], "Launch costs fall as flights add up.";
    OrbitalIndustry, "Orbital Industry", 6, 3000.0, [ReusableRockets, Robotics], [MACHINE*1.05], "Factories and power stations in orbit.";
    AsteroidMining, "Asteroid Mining", 6, 4500.0, [OrbitalIndustry], [], "Metals without mines on Earth.";
    NeuralInterface, "Neural Interfaces", 6, 2600.0, [MachineLearning, Antibiotics], [], "Brain implants, first medical, later for work.";
    Longevity, "Longevity Medicine", 6, 3200.0, [MachineLearning, Antibiotics], [], "Treatments that slow aging.";
    Fusion, "Fusion Power", 6, 3000.0, [Nuclear, MachineLearning], [ENERGY*1.8], "Abundant clean energy.";
}

/// Cost of each further step of general progress once the tree is complete for an era.
pub const FRONTIER_COST: f64 = 500.0;

pub fn has(bits: u64, t: T) -> bool {
    bits >> t as usize & 1 == 1
}

pub fn available(bits: u64, t: T) -> bool {
    !has(bits, t) && TECHS[t as usize].needs.iter().all(|&n| has(bits, n))
}

/// Bits for every tech up to and including `era`.
pub fn up_to_era(era: u8) -> u64 {
    ALL.iter()
        .filter(|&&t| TECHS[t as usize].era <= era)
        .fold(0, |b, &t| b | 1 << t as usize)
}

/// The techs of each era as bits. Eras are looked up many times per step.
const BY_ERA: [u64; ERAS.len()] = {
    let mut v = [0; ERAS.len()];
    let mut i = 0;
    while i < TECHS.len() {
        v[TECHS[i].era as usize] |= 1 << i;
        i += 1;
    }
    v
};

/// The latest era in which at least a third of the techs are known.
pub fn era_of(bits: u64) -> u8 {
    (0..ERAS.len())
        .rev()
        .find(|&e| {
            let known = (bits & BY_ERA[e]).count_ones();
            known * 3 >= BY_ERA[e].count_ones() && known > 0
        })
        .unwrap_or(0) as u8
}

/// Share of the techs from early modern to modern times that are known.
pub fn modern_share(bits: u64) -> f64 {
    const MODERN: u64 = BY_ERA[3] | BY_ERA[4] | BY_ERA[5];
    (bits & MODERN).count_ones() as f64 / MODERN.count_ones() as f64
}
