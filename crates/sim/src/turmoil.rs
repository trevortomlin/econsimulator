//! What people do that no ledger explains: faith, leaders, alliances, crises, world wars,
//! rebellions, crazes and panics. Also the rarer moods of nature.
//!
//! Only invented worlds run this on their own. Replays of real history take their wars and shocks
//! from the record. [`Happening`] can set off a single event anywhere.

use crate::economy::{modernity, transport_tech};
use crate::map::{distance, Terrain, NONE};
use crate::policy::{Gov, P};
use crate::rng::Rng;
use crate::tech::{era_of, has, T};
use crate::types::*;
use crate::world::word;
use serde::{Deserialize, Serialize};

/// How often and how hard chance strikes. 1 is normal and 0 turns a source off.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Chaos {
    pub irrational: f64,
    pub nature: f64,
    pub faith: f64,
    pub war: f64,
    pub revolt: f64,
}

impl Default for Chaos {
    fn default() -> Self {
        Self::all(1.0)
    }
}

impl Chaos {
    pub const FIELDS: [(&'static str, &'static str); 5] = [
        (
            "Irrational people",
            "Crazes, panics, herd fear, blunders, and rulers who misjudge a war.",
        ),
        (
            "Wild nature",
            "Volcanoes, floods, storms, locusts, city fires, pandemics and solar storms.",
        ),
        (
            "Religious zeal",
            "How much faith divides nations and drives unrest.",
        ),
        ("Warlike world", "How readily disputes turn into war."),
        ("Rebellious people", "How readily anger turns into revolt."),
    ];
    pub const fn all(x: f64) -> Self {
        Self {
            irrational: x,
            nature: x,
            faith: x,
            war: x,
            revolt: x,
        }
    }
    pub fn field(&mut self, i: usize) -> &mut f64 {
        match i {
            0 => &mut self.irrational,
            1 => &mut self.nature,
            2 => &mut self.faith,
            3 => &mut self.war,
            _ => &mut self.revolt,
        }
    }
}

/// Traits of a religion, each 0 to 1.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct Faith {
    /// How hard it presses for converts and against rivals.
    pub zeal: f64,
    pub tolerance: f64,
    /// How much it wants people to read.
    pub learning: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Leader {
    pub name: String,
    pub age: f64,
    /// Taste for war, 0 to 1.
    pub hawk: f64,
    pub skill: f64,
    /// How well they judge odds under pressure, 0 to 1.
    pub calm: f64,
}

impl Default for Leader {
    fn default() -> Self {
        Self {
            name: String::new(),
            age: 50.0,
            hawk: 0.5,
            skill: 0.5,
            calm: 0.5,
        }
    }
}

/// A set of wars that grew out of one.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Conflict {
    pub id: u32,
    pub start: f64,
    /// Zero while it lasts.
    pub end: f64,
    pub cause: WarCause,
    /// Bit set of the nations that took part on either side.
    pub members: u32,
    pub deaths: f64,
    /// Number of the world war, or zero.
    pub world: u32,
    /// Nuclear strikes.
    pub strikes: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RevoltKind {
    Peasant,
    Worker,
    Separatist,
    Religious,
}

impl RevoltKind {
    pub const ALL: [RevoltKind; 4] = [
        RevoltKind::Peasant,
        RevoltKind::Worker,
        RevoltKind::Separatist,
        RevoltKind::Religious,
    ];
    pub fn name(self) -> &'static str {
        match self {
            RevoltKind::Peasant => "peasant revolt",
            RevoltKind::Worker => "workers' uprising",
            RevoltKind::Separatist => "separatist rebellion",
            RevoltKind::Religious => "religious rebellion",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Outcome {
    Crushed,
    Settled,
    Independence,
    Revolution,
}

impl Outcome {
    pub fn name(self) -> &'static str {
        match self {
            Outcome::Crushed => "crushed",
            Outcome::Settled => "settled",
            Outcome::Independence => "independence",
            Outcome::Revolution => "revolution",
        }
    }
}

/// A civil war.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Revolt {
    pub nation: u8,
    pub kind: RevoltKind,
    pub regions: Vec<u16>,
    /// How close the rebels are to winning, 0 to 1.
    pub strength: f64,
    pub start: f64,
    pub end: f64,
    pub deaths: f64,
    /// Foreign nation that arms the rebels.
    pub backer: Option<u8>,
    pub outcome: Option<Outcome>,
}

/// Everything here that is not tied to one nation or region.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Turmoil {
    pub faiths: Vec<Faith>,
    pub conflicts: Vec<Conflict>,
    pub revolts: Vec<Revolt>,
    /// Revolts that are over.
    pub ended: Vec<Revolt>,
    /// Trust in a peace league, 0 to 1. Rises after a world war and is slowly forgotten.
    pub league: f64,
    /// Cooling from ash and soot, in degrees.
    pub chill: f64,
    /// Slow natural swing of the climate, in degrees.
    pub swing: f64,
    pub crazes: u32,
    pub coups: u32,
    pub assassinations: u32,
    /// People taken across the sea as slaves.
    pub shipped: f64,
}

/// An event that can be set off by hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Happening {
    War,
    HolyWar,
    WorldWar,
    NuclearStrike,
    Blocs,
    League,
    Assassination,
    Coup,
    Peasants,
    Workers,
    Separatists,
    Zealots,
    NewFaith,
    Schism,
    Secularization,
    Craze,
    Crash,
    Blunder,
    Volcano,
    LittleIceAge,
    Pandemic,
    GreatPlague,
    Drought,
    Flood,
    Storm,
    Locusts,
    CityFire,
    SolarStorm,
    Scramble,
}

impl Happening {
    pub const ALL: [(Happening, &'static str, &'static str); 29] = [
        (Happening::War, "War", "Attacks its least liked neighbor."),
        (
            Happening::HolyWar,
            "Holy war",
            "Attacks a nation of another faith.",
        ),
        (
            Happening::WorldWar,
            "World war",
            "The nations split into two camps and fight.",
        ),
        (
            Happening::NuclearStrike,
            "Nuclear strike",
            "Three regions are hit, wherever the bomb came from.",
        ),
        (
            Happening::Blocs,
            "Two blocs",
            "Every nation joins one of two alliances.",
        ),
        (
            Happening::League,
            "Peace league",
            "Nations promise to settle disputes by talking.",
        ),
        (
            Happening::Assassination,
            "Assassination",
            "The leader is killed and a rival is blamed.",
        ),
        (Happening::Coup, "Coup", "The army takes over."),
        (
            Happening::Peasants,
            "Peasant revolt",
            "The poorest regions rise.",
        ),
        (
            Happening::Workers,
            "Workers' uprising",
            "Factory regions rise.",
        ),
        (
            Happening::Separatists,
            "Separatists",
            "Regions far from the capital fight to leave.",
        ),
        (
            Happening::Zealots,
            "Religious rebellion",
            "Believers rise against the state faith.",
        ),
        (Happening::NewFaith, "New faith", "A prophet appears."),
        (
            Happening::Schism,
            "Schism",
            "Half the main faith breaks away.",
        ),
        (
            Happening::Secularization,
            "Loss of faith",
            "Many people stop believing.",
        ),
        (
            Happening::Craze,
            "Investment craze",
            "Everybody wants to buy the same thing.",
        ),
        (Happening::Crash, "Crash", "Fear takes over the markets."),
        (
            Happening::Blunder,
            "Blunder",
            "A pet project of the ruler goes wrong.",
        ),
        (
            Happening::Volcano,
            "Volcano",
            "Ash cools the whole world for years.",
        ),
        (
            Happening::LittleIceAge,
            "Little ice age",
            "A century of colder weather.",
        ),
        (
            Happening::Pandemic,
            "Pandemic",
            "A new disease spreads along trade routes.",
        ),
        (
            Happening::GreatPlague,
            "Great plague",
            "Like the Black Death where medicine is weak.",
        ),
        (
            Happening::Drought,
            "Drought",
            "Failed rains across a third of the land.",
        ),
        (Happening::Flood, "Flood", "Rivers and coasts under water."),
        (Happening::Storm, "Storm", "A cyclone hits the coast."),
        (
            Happening::Locusts,
            "Locusts and blight",
            "Most of a harvest is eaten.",
        ),
        (Happening::CityFire, "City fire", "The capital burns."),
        (
            Happening::SolarStorm,
            "Solar storm",
            "Power grids and satellites fail.",
        ),
        (
            Happening::Scramble,
            "Scramble for colonies",
            "Takes up to four overseas regions from the weakest nations, as in the 1880s.",
        ),
    ];
    pub fn name(self) -> &'static str {
        Self::ALL.iter().find(|x| x.0 == self).map_or("", |x| x.1)
    }
    /// Whether it needs several nations with borders and armies, which replays do not have.
    pub fn needs_rivals(self) -> bool {
        !matches!(
            self,
            Happening::Craze
                | Happening::Crash
                | Happening::Blunder
                | Happening::Volcano
                | Happening::Pandemic
                | Happening::Drought
                | Happening::Flood
                | Happening::Storm
                | Happening::Locusts
                | Happening::CityFire
                | Happening::SolarStorm
                | Happening::LittleIceAge
        )
    }
}

/// Last entry of [`Region::religion`]: people without one.
pub const UNBELIEF: usize = NRELIGION - 1;

/// Autocracies that lose their leader to an assassin turn democratic this much more often
/// (Jones and Olken 2009).
const TYRANT_SHOT: f64 = 0.13;

impl World {
    /// Whether this world makes its own history.
    pub fn wild(&self) -> bool {
        self.history.is_none() && !self.frozen
    }

    pub(crate) fn turmoil(&mut self, dt: f64) {
        self.crazes(dt);
        self.run_revolts(dt);
        self.nuclear_risk(dt);
        if !self.new_year(dt) {
            return;
        }
        self.leaders();
        self.believe();
        self.align();
        self.herd();
        self.rise_up();
        self.follow_conflicts();
        self.wild_nature();
        self.turmoil.league *= 0.975;
        // Swings of a few tenths of a degree that last for generations.
        let pull = 1.0 - 1.0 / 120.0;
        self.turmoil.swing =
            self.turmoil.swing * pull + 0.045 * self.chaos.nature.sqrt() * self.rng.normal();
    }

    /// Share of the harvest lost to cold.
    pub(crate) fn cold(&self, tech: u64) -> f64 {
        let t = &self.turmoil;
        (0.13 * t.chill - 0.07 * t.swing) * (1.0 - 0.5 * modernity(tech))
    }

    fn living(&self) -> Vec<usize> {
        (0..self.nations.len())
            .filter(|&i| self.nations[i].alive)
            .collect()
    }

    fn lands(&self, nation: usize) -> Vec<usize> {
        (0..self.regions.len())
            .filter(|&r| self.regions[r].owner as usize == nation)
            .collect()
    }

    pub fn allied(&self, a: usize, b: usize) -> bool {
        self.nations[a].pacts >> b & 1 == 1
    }

    fn ally(&mut self, a: usize, b: usize, on: bool) {
        for (x, y) in [(a, b), (b, a)] {
            let bit = 1 << y;
            let p = &mut self.nations[x].pacts;
            *p = if on { *p | bit } else { *p & !bit };
        }
    }

    /// Gives a developed start the grudges, minorities and faiths that settling leaves out.
    pub(crate) fn stir(&mut self, seed: u64) {
        let mut dice = Rng::new(seed ^ 0x571E);
        let homes: [usize; 3] = std::array::from_fn(|_| {
            let r = dice.below(self.regions.len());
            self.regions[r].city as usize
        });
        let lost = 0.3 * modernity(self.nations[0].tech);
        let owners: Vec<u8> = self.regions.iter().map(|r| r.owner).collect();
        let width = self.width;
        for r in &mut self.regions {
            let far = |h: usize| distance(homes[h], r.city as usize, width);
            let main = (0..3)
                .min_by(|&a, &b| far(a).total_cmp(&far(b)))
                .unwrap_or(0);
            r.religion = [0.02; NRELIGION];
            r.religion[UNBELIEF] = (lost * dice.range(0.5, 1.5)) as f32;
            r.religion[main + 1] = dice.range(0.5, 0.9) as f32;
            let sum: f32 = r.religion.iter().sum();
            r.religion.iter_mut().for_each(|x| *x /= sum);
            let mut near = r.neighbors.iter().map(|&q| owners[q as usize]);
            let other = near.find(|&o| o != r.owner && o != NONE);
            if let (Some(o), true) = (other, dice.f() < 0.5) {
                let share = dice.range(0.2, 0.7) as f32;
                r.culture[r.owner as usize] -= share;
                r.culture[o as usize] += share;
            }
        }
        for i in 0..self.nations.len() {
            self.nations[i].legitimacy = dice.range(0.35, 0.8);
            for j in 0..i {
                let x = (0.35 * dice.normal()).clamp(-0.8, 0.8);
                self.nations[i].relations[j] = x;
                self.nations[j].relations[i] = x;
            }
        }
    }

    pub(crate) fn drop_pacts(&mut self, i: usize) {
        for j in 0..self.nations.len() {
            self.ally(i, j, false);
        }
    }

    // Leaders.

    fn new_leader(&mut self, i: usize) {
        let n = &self.nations[i];
        // Voters and generals turn to hard men when times are bad.
        let anger = (1.0 - n.mood).max(0.0) + (0.5 - n.legitimacy).max(0.0);
        let hawk = 0.15 + 0.5 * self.cultures[i].militarism + 0.5 * anger;
        let age = if n.gov == Gov::Monarchy { 22.0 } else { 38.0 };
        let r = &mut self.rng;
        let leader = Leader {
            name: word(r, 2),
            age: age + 25.0 * r.f(),
            hawk: (hawk + 0.2 * r.normal()).clamp(0.0, 1.0),
            skill: r.f(),
            calm: r.f(),
        };
        self.nations[i].leader = leader;
    }

    fn leaders(&mut self) {
        for i in self.living() {
            if self.nations[i].leader.name.is_empty() {
                self.new_leader(i);
            }
            let n = &mut self.nations[i];
            n.leader.age += 1.0;
            let old = n.leader.age;
            let elected = n.gov.voice() > 0.5;
            let dies = 0.008 * (0.085 * (old - 45.0)).exp().max(1.0);
            let voted_out = if elected {
                0.12 + 0.3 * (1.0 - n.mood).max(0.0)
            } else {
                0.0
            };
            let shaky = (0.55 - n.legitimacy).max(0.0) * (1.0 - n.gov.voice());
            let poor = 1.0 - 0.7 * modernity(n.tech) * n.gov.voice();
            if self.rng.f() < 0.0035 * self.chaos.irrational {
                self.assassinate(i);
            } else if self.rng.f() < 0.10 * shaky * poor * self.chaos.revolt {
                self.coup(i);
            } else if self.rng.f() < dies {
                let heirs = !elected && self.rng.f() < 0.08;
                let name = self.nations[i].leader.name.clone();
                self.new_leader(i);
                if heirs {
                    for r in self.lands(i) {
                        self.regions[r].unrest += 0.12;
                    }
                    let text = format!("fell into a fight over who follows {name}");
                    self.log(i as u8, EventKind::Politics, text);
                }
            } else if self.rng.f() < voted_out {
                self.new_leader(i);
            }
            let n = &self.nations[i];
            let odds =
                0.012 * self.chaos.irrational * (1.3 - n.leader.skill) * (1.2 - n.gov.voice());
            if self.rng.f() < odds {
                self.blunder(i);
            }
        }
    }

    fn assassinate(&mut self, i: usize) {
        self.turmoil.assassinations += 1;
        let n = &self.nations[i];
        let name = n.leader.name.clone();
        let tyrant = n.gov.voice() < 0.5 && era_of(n.tech) >= 4;
        let rival = self
            .living()
            .into_iter()
            .filter(|&j| j != i && n.contact[j] && n.relations[j] < 0.0)
            .min_by(|&a, &b| n.relations[a].total_cmp(&n.relations[b]));
        self.new_leader(i);
        let mut text = format!("lost its leader {name} to an assassin");
        if tyrant && self.rng.f() < TYRANT_SHOT {
            self.nations[i].switch_to(Gov::Democracy);
            text += " and turned to democracy";
        }
        if let (Some(j), true) = (rival, self.rng.f() < 0.4) {
            text += &format!(" and blames {}", self.nations[j].name);
            self.sour(i, j, 0.45);
        }
        self.log(i as u8, EventKind::Politics, text);
    }

    fn coup(&mut self, i: usize) {
        self.turmoil.coups += 1;
        self.new_leader(i);
        let n = &mut self.nations[i];
        n.leader.hawk = (n.leader.hawk + 0.15).min(1.0);
        let gov = match era_of(n.tech) {
            0..=2 => Gov::Despotism,
            3 => Gov::Monarchy,
            _ => Gov::Authoritarian,
        };
        n.switch_to(gov);
        n.legitimacy = 0.5;
        let text = format!("had a coup. {} rules now", n.leader.name);
        self.log(i as u8, EventKind::Politics, text);
    }

    fn blunder(&mut self, i: usize) {
        const FOLLIES: [&str; 5] = [
            "built a ruinous monument",
            "purged its best officials",
            "botched a land reform",
            "outlawed half its trade",
            "chased a worthless invention",
        ];
        let k = self.rng.below(FOLLIES.len());
        let planned = self.nations[i].gov == Gov::Command;
        let (kind, size) = if k == 2 || planned {
            (ShockKind::Harvest, self.rng.range(0.08, 0.25))
        } else {
            (ShockKind::Output, self.rng.range(0.015, 0.05))
        };
        self.jolt(i, kind, size, 3.0);
        let who = self.nations[i].leader.name.clone();
        let text = format!("{} under {who}", FOLLIES[k]);
        self.log(i as u8, EventKind::Politics, text);
    }

    fn jolt(&mut self, i: usize, kind: ShockKind, size: f64, years: f64) {
        self.nations[i].shocks.push(Shock {
            kind,
            size,
            years,
            age: 0.0,
        });
    }

    fn sour(&mut self, a: usize, b: usize, by: f64) {
        let x = (self.nations[a].relations[b] - by).max(-1.0);
        self.nations[a].relations[b] = x;
        self.nations[b].relations[a] = x;
    }

    // Faith.

    /// Whether two nations hold different faiths, times how much they care, 0 to 1.
    pub(crate) fn heresy(&self, a: usize, b: usize) -> f64 {
        let (a, b) = (&self.nations[a], &self.nations[b]);
        if a.faith == b.faith || a.faith == 0 || b.faith == 0 {
            return 0.0;
        }
        (a.zeal * b.zeal).sqrt() * self.chaos.faith
    }

    fn believe(&mut self) {
        let faiths = &self.turmoil.faiths;
        let mut sums = [[0.0; NRELIGION]; MAXN];
        for r in self.regions.iter_mut().filter(|r| r.owner != NONE) {
            let n = &self.nations[r.owner as usize];
            // Schooling and comfort thin the pews, a state church fills them again.
            let ease_off = 0.007
                * modernity(n.tech)
                * r.literacy
                * (r.pop[0].living / 12.0).min(1.0)
                * (1.0 + 2.0 * (n.gov == Gov::Command) as u8 as f64);
            let church = n.p(P::StateFaith);
            let force = 0.012 * church * (1.3 - n.p(P::FaithFreedom));
            for k in 0..UNBELIEF {
                let mine = k != 0 && k == n.faith as usize;
                let gone = r.religion[k] * (ease_off * (1.0 - 0.6 * church)) as f32;
                r.religion[k] -= gone;
                r.religion[UNBELIEF] += gone;
                if !mine && n.faith > 0 {
                    let gone = r.religion[k] * force as f32;
                    r.religion[k] -= gone;
                    r.religion[n.faith as usize] += gone;
                }
            }
            // Believers have more children, and some doubters return.
            if n.faith > 0 {
                let back = 0.004 * r.religion[UNBELIEF];
                r.religion[UNBELIEF] -= back;
                r.religion[n.faith as usize] += back;
            }
            let people = r.people();
            for (x, y) in sums[r.owner as usize].iter_mut().zip(r.religion) {
                *x += y as f64 * people;
            }
        }
        let mut news = Vec::new();
        for n in self.nations.iter_mut().filter(|n| n.alive) {
            let s = &sums[n.id as usize];
            let all = s.iter().sum::<f64>().max(1.0);
            let top = (1..UNBELIEF)
                .max_by(|&a, &b| s[a].total_cmp(&s[b]))
                .unwrap_or(1);
            let mine = s[n.faith as usize] / all;
            if s[top] / all > 0.4 && (n.faith == 0 || s[top] / all > mine + 0.1) {
                if n.faith != top as u8 {
                    news.push((n.id, top));
                }
                n.faith = top as u8;
            }
            let share = if n.faith == 0 {
                0.0
            } else {
                s[n.faith as usize] / all
            };
            let f = faiths[n.faith as usize];
            n.zeal = share * f.zeal * (1.0 - s[UNBELIEF] / all);
            n.learning = share * (f.learning - 0.5);
        }
        for (id, k) in news {
            let text = format!("took {} as its faith", self.religions[k]);
            self.log(id, EventKind::Politics, text);
        }
        // Merchants carry their gods with them.
        for i in self.living() {
            let j = self.rng.below(self.nations.len());
            let (a, b) = (&self.nations[i], &self.nations[j]);
            if i == j || !b.alive || !a.contact[j] || a.faith == b.faith || a.faith == 0 {
                continue;
            }
            let reach =
                0.004 * self.turmoil.faiths[a.faith as usize].zeal * a.relations[j].max(0.0);
            let (k, at) = (a.faith as usize, b.capital as usize);
            let r = &mut self.regions[at];
            let won = r.religion[0] * reach as f32 * 5.0;
            r.religion[0] -= won;
            r.religion[k] += won;
        }
        let print = self
            .nations
            .iter()
            .any(|n| n.alive && has(n.tech, T::Printing));
        let rate = 0.0012 + 0.005 * print as u8 as f64;
        if self.rng.f() < rate * self.chaos.faith {
            self.schism();
        }
    }

    fn free_faith(&self) -> Option<usize> {
        (1..UNBELIEF).find(|&k| self.regions.iter().all(|r| r.religion[k] < 0.05))
    }

    fn new_traits(&mut self, k: usize) {
        let r = &mut self.rng;
        self.turmoil.faiths[k] = Faith {
            zeal: r.f(),
            tolerance: r.f(),
            learning: r.f(),
        };
        self.religions[k] = word(r, 2) + "ism";
    }

    fn found_faith(&mut self, region: usize) {
        if let Some(k) = self.free_faith() {
            self.new_traits(k);
            self.regions[region].religion = std::array::from_fn(|x| (x == k) as u8 as f32);
            let text = format!("became the birthplace of {}", self.religions[k]);
            self.log(self.regions[region].owner, EventKind::Politics, text);
        }
    }

    fn schism(&mut self) {
        let mut size = [0.0; NRELIGION];
        for r in &self.regions {
            for (x, y) in size.iter_mut().zip(r.religion) {
                *x += y as f64 * r.people();
            }
        }
        let old = (1..UNBELIEF)
            .max_by(|&a, &b| size[a].total_cmp(&size[b]))
            .unwrap_or(1);
        if size[old] < 0.2 * size.iter().sum::<f64>() {
            return;
        }
        let Some(new) = self.free_faith() else { return };
        self.new_traits(new);
        // Reformers want people to read the texts for themselves.
        self.turmoil.faiths[new].learning = 0.6 + 0.4 * self.rng.f();
        self.turmoil.faiths[new].zeal = 0.5 + 0.5 * self.rng.f();
        let side: Vec<bool> = (0..MAXN).map(|_| self.rng.f() < 0.45).collect();
        for r in self.regions.iter_mut().filter(|r| r.owner != NONE) {
            let part = if side[r.owner as usize] { 0.75 } else { 0.12 };
            let moved = r.religion[old] * part;
            r.religion[old] -= moved;
            r.religion[new] += moved;
        }
        let text = format!(
            "{} split. Reformers founded {}",
            self.religions[old], self.religions[new]
        );
        self.log(NONE, EventKind::Politics, text);
    }

    // Alliances and world wars.

    /// How much alliances, faith, leaders and the memory of a world war shift relations.
    pub(crate) fn affinity(&self, i: usize, j: usize) -> f64 {
        let (a, b) = (&self.nations[i], &self.nations[j]);
        let kin = a.faith != 0 && a.faith == b.faith;
        0.12 * kin as u8 as f64 * (a.zeal * b.zeal).sqrt() * self.chaos.faith
            - 0.45 * self.heresy(i, j)
            + 0.30 * self.allied(i, j) as u8 as f64
            + 0.20 * self.turmoil.league
            - 0.15 * (a.leader.hawk + b.leader.hawk - 1.0)
    }

    /// A border clash, an insult or a stray shell. Hot heads make it worse.
    pub(crate) fn incident(&mut self, i: usize, j: usize) {
        let heat = self.nations[i].leader.hawk + self.nations[j].leader.hawk;
        let rate =
            0.02 * (0.4 + heat) * self.chaos.war.min(4.0) * (1.0 - 0.5 * self.turmoil.league);
        if self.nations[i].relations[j] < 0.05 && self.rng.f() < rate {
            let by = self.rng.range(0.2, 0.5);
            self.sour(i, j, by);
            let text = format!("had a border clash with {}", self.nations[j].name);
            self.log(i as u8, EventKind::War, text);
        }
    }

    /// Strength with a share of what allies would send.
    pub(crate) fn backed_strength(&self, i: usize) -> f64 {
        let allies = (0..self.nations.len()).filter(|&j| self.allied(i, j));
        self.nations[i].strength()
            + allies
                .map(|j| 0.4 * self.nations[j].strength())
                .sum::<f64>()
    }

    fn align(&mut self) {
        let all = self.living();
        // Courts can keep up with a few friends, however many nations there are.
        let crowd = (10.0 / all.len().max(1) as f64).min(1.0);
        let most = 4;
        for (x, &i) in all.iter().enumerate() {
            for &j in &all[..x] {
                let (a, b) = (&self.nations[i], &self.nations[j]);
                let rel = a.relations[j];
                if self.allied(i, j) {
                    if rel < -0.1 || self.rng.f() < 0.02 {
                        self.ally(i, j, false);
                    }
                    continue;
                }
                let able = has(a.tech, T::Law) && has(b.tech, T::Law) && a.contact[j];
                if !able || rel < 0.0 || a.pacts.count_ones().max(b.pacts.count_ones()) >= most {
                    continue;
                }
                let foes = all
                    .iter()
                    .filter(|&&k| a.relations[k] < -0.3 && b.relations[k] < -0.3)
                    .count();
                let alike = (a.gov == b.gov) as u8 + (a.faith == b.faith && a.faith > 0) as u8;
                let rate = 0.004 + 0.045 * foes.min(3) as f64 + 0.006 * alike as f64;
                // It takes two: a nation that wants no allies gets none.
                let both = a.p(P::Alliances).min(b.p(P::Alliances));
                if self.rng.f() < rate * 2.0 * both * crowd {
                    self.ally(i, j, true);
                    let text = format!("formed an alliance with {}", self.nations[j].name);
                    self.log(i as u8, EventKind::Politics, text);
                }
            }
        }
    }

    /// Whether `a` can get at `b`.
    fn can_reach(&self, a: usize, b: usize) -> bool {
        let sail = |i: usize| has(self.nations[i].tech, T::Navigation);
        (sail(a) && sail(b)) || self.touching(a, b)
    }

    pub(crate) fn touching(&self, a: usize, b: usize) -> bool {
        self.regions.iter().any(|r| {
            r.owner as usize == a
                && r.neighbors
                    .iter()
                    .any(|&q| self.regions[q as usize].owner as usize == b)
        })
    }

    /// Starts a war and lets allies decide whether to keep their word.
    pub(crate) fn go_to_war(&mut self, a: usize, b: usize, cause: WarCause) {
        let id = self.turmoil.conflicts.len() as u32;
        self.turmoil.conflicts.push(Conflict {
            id,
            start: self.year,
            end: 0.0,
            cause,
            members: 0,
            deaths: 0.0,
            world: 0,
            strikes: 0,
        });
        self.ally(a, b, false);
        self.open_front(a, b, cause, id);
        // Side of each nation: attacker, defender or neither.
        let mut camp = [0i8; MAXN];
        (camp[a], camp[b]) = (1, -1);
        // Nobody goes to war with a great power over a distant coast.
        let care = if cause == WarCause::Empire { 0.2 } else { 1.0 };
        let mut line = vec![(a, 0.40 * care), (b, 0.60 * care)];
        while let Some((x, odds)) = line.pop() {
            let foe = if camp[x] > 0 { b } else { a };
            for k in self.living() {
                if camp[k] != 0 || !self.allied(x, k) || self.allied(k, foe) {
                    continue;
                }
                let n = &self.nations[k];
                let keen = 0.6 + 0.8 * n.leader.hawk - n.exhaustion;
                if !self.can_reach(k, foe) || self.rng.f() > odds * keen {
                    continue;
                }
                camp[k] = camp[x];
                self.open_front(k, foe, WarCause::Alliance, id);
                line.push((k, 0.8 * odds));
            }
        }
    }

    pub(crate) fn open_front(&mut self, a: usize, b: usize, cause: WarCause, conflict: u32) {
        if self.at_war(a as u8, b as u8) {
            return;
        }
        self.ally(a, b, false);
        self.turmoil.conflicts[conflict as usize].members |= 1 << a | 1 << b;
        self.wars.push(War {
            attacker: a as u8,
            defender: b as u8,
            start: self.year,
            cause,
            deaths: 0.0,
            conflict,
        });
        let text = format!("went to war with {} {}", self.nations[b].name, cause.why());
        self.log(a as u8, EventKind::War, text);
    }

    fn follow_conflicts(&mut self) {
        let total: f64 = self
            .nations
            .iter()
            .filter(|n| n.alive)
            .map(|n| n.flows.gdp)
            .sum();
        let late = self
            .nations
            .iter()
            .any(|n| n.alive && has(n.tech, T::Navigation));
        let last = self
            .turmoil
            .conflicts
            .iter()
            .map(|c| c.world)
            .max()
            .unwrap_or(0);
        for k in 0..self.turmoil.conflicts.len() {
            let c = &self.turmoil.conflicts[k];
            if c.end > 0.0 {
                continue;
            }
            let on = self.wars.iter().any(|w| w.conflict == c.id);
            let world = c.world;
            let count = c.members.count_ones() as usize;
            let size: f64 = self
                .nations
                .iter()
                .filter(|n| n.alive && c.members >> n.id & 1 == 1)
                .map(|n| n.flows.gdp)
                .sum();
            let half = count >= 4 && 2 * count >= self.living().len();
            if on && world == 0 && late && half && size > 0.6 * total {
                self.turmoil.conflicts[k].world = last + 1;
                let text = format!(
                    "World war {} has begun. {count} nations are in it",
                    last + 1
                );
                self.log(NONE, EventKind::War, text);
                return;
            }
            if !on {
                self.turmoil.conflicts[k].end = self.year;
                if world > 0 {
                    self.turmoil.league = 1.0;
                    let dead = self.turmoil.conflicts[k].deaths / 1000.0;
                    let text = format!(
                        "World war {world} is over after {dead:.0} thousand deaths. The survivors found a peace league"
                    );
                    self.log(NONE, EventKind::War, text);
                }
            }
        }
    }

    fn nuclear_risk(&mut self, dt: f64) {
        for k in 0..self.wars.len() {
            let w = &self.wars[k];
            let (a, b, id) = (w.attacker as usize, w.defender as usize, w.conflict);
            let armed = |i: usize| has(self.nations[i].tech, T::Nuclear);
            let (x, y) = (armed(a), armed(b));
            if !x && !y {
                continue;
            }
            let rash = |i: usize| {
                let l = &self.nations[i].leader;
                (0.4 + l.hawk) * (1.4 - l.calm)
            };
            let who = if !y || (x && rash(a) > rash(b)) { a } else { b };
            let foe = a + b - who;
            // Nobody has used the bomb against a nation that can answer.
            let rate = if x && y { 0.012 } else { 0.05 } * rash(who) * self.chaos.irrational;
            if self.rng.event(rate, dt) {
                let hits = 1 + self.rng.below(3);
                self.strike(foe, hits, id);
                if x && y {
                    let back = 1 + self.rng.below(4);
                    self.strike(who, back, id);
                }
                let text = format!("used nuclear weapons against {}", self.nations[foe].name);
                self.log(who as u8, EventKind::War, text);
                for i in self.living() {
                    self.jolt(i, ShockKind::Confidence, 0.35, 2.0);
                }
            }
        }
    }

    fn strike(&mut self, target: usize, hits: usize, conflict: u32) {
        let mut lands = self.lands(target);
        lands.sort_by(|&a, &b| {
            self.regions[b]
                .people()
                .total_cmp(&self.regions[a].people())
        });
        let mut dead = 0.0;
        let hits = hits.min(lands.len().div_ceil(2));
        for &r in lands.iter().take(hits) {
            dead += self.ruin(r, 0.25, 0.5, 0.5);
            self.regions[r].harvest *= 0.6;
        }
        self.nations[target].exhaustion = 1.0;
        self.turmoil.chill += 0.2 * hits as f64;
        if let Some(c) = self.turmoil.conflicts.get_mut(conflict as usize) {
            c.deaths += dead;
            c.strikes += hits as u32;
        }
    }

    /// Kills people and destroys roads and firms in a region, each as a share. Returns the dead.
    fn ruin(&mut self, region: usize, kill: f64, roads: f64, works: f64) -> f64 {
        let r = &mut self.regions[region];
        let dead = r.people() * kill;
        for q in &mut r.pop {
            q.n *= 1.0 - kill;
        }
        r.infra *= 1.0 - roads;
        if let Some(n) = self.nations.get_mut(r.owner as usize) {
            for f in n.firms.iter_mut().filter(|f| f.region as usize == region) {
                f.capital *= 1.0 - works;
            }
        }
        dead
    }

    // Crowds and money.

    fn crazes(&mut self, dt: f64) {
        const FADS: [&str; 6] = [
            "canal shares",
            "railway shares",
            "land",
            "tulips",
            "technology shares",
            "a new kind of money",
        ];
        let wild = self.chaos.irrational;
        for i in self.living() {
            let n = &mut self.nations[i];
            let m = if has(n.tech, T::JointStock) {
                modernity(n.tech)
            } else {
                0.0
            };
            n.nerves += -0.6 * n.nerves * dt + 0.045 * wild * m * dt.sqrt() * n.rng.normal();
            if n.hype == 0.0 {
                if n.mood > 0.95 && n.rng.event(0.05 * wild * m, dt) {
                    n.hype = 0.08;
                    self.turmoil.crazes += 1;
                    let what = FADS[n.rng.below(FADS.len())];
                    let text = format!("is gripped by a craze for {what}");
                    self.log(i as u8, EventKind::Finance, text);
                }
                continue;
            }
            n.hype += 1.1 * n.hype * (1.0 - n.hype) * dt;
            let (hype, fear) = (n.hype, 0.04 + 0.5 * n.hype * n.hype);
            if n.rng.event(fear, dt) {
                self.crash(i, hype);
            }
        }
    }

    fn crash(&mut self, i: usize, hype: f64) {
        self.nations[i].hype = 0.0;
        self.jolt(i, ShockKind::Confidence, 0.08 + 0.3 * hype, 2.5);
        self.jolt(i, ShockKind::BankLosses, 0.05 * hype, 2.0);
        self.log(
            i as u8,
            EventKind::Finance,
            "saw the craze end in a crash".into(),
        );
        // Fear crosses borders faster than goods.
        for j in self.living() {
            if j == i || !self.nations[i].contact[j] || self.rng.f() > 0.35 {
                continue;
            }
            let size = if self.nations[j].hype > 0.0 {
                0.2
            } else {
                0.07
            };
            self.nations[j].hype = 0.0;
            let size = size * modernity(self.nations[j].tech) * (0.4 + hype);
            self.jolt(j, ShockKind::Confidence, size, 2.0);
        }
    }

    /// Riots are catching, and rumors start some without any cause.
    fn herd(&mut self) {
        let wild = self.chaos.irrational;
        let old: Vec<f64> = self.regions.iter().map(|r| r.unrest).collect();
        for r in self.regions.iter_mut().filter(|r| r.owner != NONE) {
            let near = r.neighbors.iter().map(|&q| old[q as usize]);
            let worst = near.fold(0.0, f64::max);
            r.unrest += 0.08 * wild * (worst - r.unrest).max(0.0);
            if self.rng.f() < 0.004 * wild {
                r.unrest += self.rng.range(0.05, 0.3);
            }
            r.unrest = r.unrest.min(1.0);
        }
    }

    // Rebellion.

    fn rise_up(&mut self) {
        for i in self.living() {
            if self.turmoil.revolts.iter().any(|r| r.nation as usize == i) {
                continue;
            }
            let n = &self.nations[i];
            // News of a revolution next door travels, as in 1848 and 2011.
            let spark = self
                .turmoil
                .revolts
                .iter()
                .any(|r| n.contact[r.nation as usize]) as u8 as f64;
            let weak = (0.6 - n.legitimacy).max(0.0) + 0.5 * n.exhaustion;
            let lands = self.lands(i);
            let hot = lands
                .iter()
                .copied()
                .max_by(|&a, &b| self.regions[a].unrest.total_cmp(&self.regions[b].unrest));
            let Some(hot) = hot else { continue };
            let anger = self.regions[hot].unrest + 0.15 * weak + 0.04 * spark - 0.27;
            // Rich democracies almost never see civil war, poor weak states often do.
            let rich = modernity(n.tech) * (0.4 + 0.6 * n.gov.voice());
            let split = 1.0 - self.regions[hot].culture[i] as f64;
            let vast = (lands.len() as f64 / self.span(i) - 1.0).clamp(0.0, 4.0);
            let spite = 0.004 + (0.012 + 0.005 * vast) * split * (1.2 - n.gov.voice());
            // Colonies want out once their people read newspapers and hear the radio.
            let free = self.regions[hot].colony && has(n.tech, T::Radio);
            let spite = spite + 0.06 * free as u8 as f64 * self.regions[hot].literacy;
            let rate =
                (0.45 * anger.max(0.0).powf(1.5) + spite) * (1.0 - 0.6 * rich) * self.chaos.revolt;
            if self.rng.f() < rate {
                let kind = self.motive(i, hot);
                self.revolt(i, hot, kind);
            }
        }
    }

    /// How many regions one army and one court can hold together.
    fn span(&self, i: usize) -> f64 {
        5.0 + 22.0 * transport_tech(self.nations[i].tech)
    }

    fn motive(&self, i: usize, at: usize) -> RevoltKind {
        let (n, r) = (&self.nations[i], &self.regions[at]);
        let heretic = if n.faith == 0 {
            0.0
        } else {
            (1.0 - r.religion[n.faith as usize] - r.religion[0]) as f64
                * n.zeal
                * (1.2 - n.p(P::FaithFreedom))
                * 2.0
                * self.chaos.faith
        };
        let foreign = 1.0 - r.culture[i] as f64;
        let away = n.capital as usize != at;
        let far = away as u8 as f64 * (foreign + 0.1);
        let far = far + 0.5 * r.colony as u8 as f64;
        let bread = 0.3;
        if heretic > far.max(bread) {
            RevoltKind::Religious
        } else if far > bread {
            RevoltKind::Separatist
        } else if era_of(n.tech) >= 4 {
            RevoltKind::Worker
        } else {
            RevoltKind::Peasant
        }
    }

    fn revolt(&mut self, i: usize, at: usize, kind: RevoltKind) {
        let held = self.lands(i).len();
        let capital = self.nations[i].capital;
        let mut regions = vec![at as u16];
        // Overstretched empires lose whole wings, as Rome, the Caliphate and the Mongols did.
        let most = if held as f64 > 1.5 * self.span(i) {
            (held / 4).max(6)
        } else {
            (held / 2).clamp(1, 6)
        };
        let mut k = 0;
        while k < regions.len() && regions.len() < most {
            for &q in &self.regions[regions[k] as usize].neighbors {
                let ours = self.regions[q as usize].owner as usize == i;
                let free = kind != RevoltKind::Separatist || q != capital;
                if ours && free && regions.len() < most && !regions.contains(&q) {
                    regions.push(q);
                }
            }
            k += 1;
        }
        // Enemies arm rebels when they can get weapons to them.
        let backer = self.living().into_iter().find(|&j| {
            let n = &self.nations[i];
            j != i && n.contact[j] && n.relations[j] < -0.25 && self.can_reach(j, i)
        });
        let place = self.regions[at].name.clone();
        let mut text = format!("faces a {} around {place}", kind.name());
        if let Some(b) = backer {
            text += &format!(", armed by {}", self.nations[b].name);
        }
        self.log(i as u8, EventKind::Politics, text);
        self.turmoil.revolts.push(Revolt {
            nation: i as u8,
            kind,
            regions,
            strength: 0.25,
            start: self.year,
            end: 0.0,
            deaths: 0.0,
            backer: backer.map(|b| b as u8),
            outcome: None,
        });
    }

    fn run_revolts(&mut self, dt: f64) {
        let mut k = 0;
        while k < self.turmoil.revolts.len() {
            let mut v = self.turmoil.revolts[k].clone();
            let i = v.nation as usize;
            v.regions
                .retain(|&r| self.regions[r as usize].owner == v.nation);
            if !self.nations[i].alive || v.regions.is_empty() {
                self.turmoil.revolts.swap_remove(k);
                continue;
            }
            let fighting = self
                .wars
                .iter()
                .any(|w| w.attacker == v.nation || w.defender == v.nation);
            let count = v.regions.len() as f64;
            let anger = v
                .regions
                .iter()
                .map(|&r| self.regions[r as usize].unrest)
                .sum::<f64>()
                / count;
            let n = &self.nations[i];
            let people: f64 = self
                .lands(i)
                .iter()
                .map(|&r| self.regions[r].people())
                .sum();
            // One army cannot be everywhere in a large empire.
            let thin = (self.span(i) / self.lands(i).len() as f64).min(1.0);
            let army = (n.soldiers / (0.008 * people).max(1.0)).clamp(0.3, 2.0)
                * (0.7 + 0.6 * n.leader.skill)
                * (1.0 - 0.6 * n.exhaustion)
                * if fighting { 0.6 } else { 1.0 }
                * thin;
            let help = 0.05 * v.backer.is_some() as u8 as f64;
            let push =
                0.5 * (anger - 0.3) + help + 0.05 * v.strength - 0.1 * army + 0.12 * (1.0 - thin);
            v.strength += push * dt + 0.13 * dt.sqrt() * self.rng.normal();
            for &r in &v.regions {
                let r = r as usize;
                let hurt = 0.2 + v.strength.clamp(0.0, 1.0);
                v.deaths += self.ruin(
                    r,
                    0.004 * hurt * dt,
                    (0.05 * hurt * dt).min(0.5),
                    (0.04 * hurt * dt).min(0.5),
                );
                let x = &mut self.regions[r].unrest;
                *x += (0.5 - *x).max(0.0) * ease(0.3, dt);
            }
            let voice = self.nations[i].gov.voice();
            let years = self.year - v.start;
            let talks = (0.025 + 0.06 * voice) * (years / 3.0).min(2.0);
            let outcome = if v.strength <= 0.02 {
                Some(Outcome::Crushed)
            } else if v.strength >= 0.98 {
                Some(match v.kind {
                    RevoltKind::Separatist => Outcome::Independence,
                    RevoltKind::Religious if !v.regions.contains(&self.nations[i].capital) => {
                        Outcome::Independence
                    }
                    _ => Outcome::Revolution,
                })
            } else if self.rng.event(talks, dt) {
                Some(Outcome::Settled)
            } else {
                None
            };
            match outcome {
                Some(o) => {
                    self.turmoil.revolts.swap_remove(k);
                    self.end_revolt(v, o);
                }
                None => {
                    self.turmoil.revolts[k] = v;
                    k += 1;
                }
            }
        }
    }

    /// Rebels put themselves under the smallest nation next door. False if there is none.
    fn defect(&mut self, from: usize, group: &[usize]) -> bool {
        let next_door = |w: &World, j: usize| {
            group.iter().any(|&r| {
                let mut near = w.regions[r].neighbors.iter();
                near.any(|&q| w.regions[q as usize].owner as usize == j)
            })
        };
        let hosts = self.living().into_iter();
        let host = hosts
            .filter(|&j| j != from && next_door(self, j))
            .min_by_key(|&j| self.lands(j).len());
        let Some(host) = host else { return false };
        for &r in group {
            self.transfer(r, host);
        }
        let text = format!("took in rebel lands of {}", self.nations[from].name);
        self.log(host as u8, EventKind::Politics, text);
        true
    }

    fn end_revolt(&mut self, mut v: Revolt, mut outcome: Outcome) {
        let i = v.nation as usize;
        if outcome == Outcome::Independence {
            let group: Vec<usize> = v.regions.iter().map(|&r| r as usize).collect();
            let whole = self.lands(i).len() <= group.len();
            // With no room for another nation the rebels join a neighbor, or settle for home rule.
            if whole || !(self.break_away(i, &group) || self.defect(i, &group)) {
                outcome = Outcome::Settled;
            }
        }
        let calm = match outcome {
            Outcome::Crushed => 0.55,
            Outcome::Settled => 0.6,
            Outcome::Independence => 1.0,
            Outcome::Revolution => 0.7,
        };
        for &r in &v.regions {
            self.regions[r as usize].unrest *= calm;
        }
        let kind = v.kind.name();
        match outcome {
            Outcome::Revolution => {
                self.drop_pacts(i);
                let n = &mut self.nations[i];
                n.revolution(v.kind == RevoltKind::Worker);
                self.new_leader(i);
            }
            Outcome::Settled => {
                let n = &mut self.nations[i];
                n.legitimacy = (n.legitimacy + 0.1).min(1.0);
                let text = format!("ended a {kind} with concessions");
                self.log(i as u8, EventKind::Politics, text);
            }
            Outcome::Crushed => {
                let text = format!("crushed a {kind}");
                self.log(i as u8, EventKind::Politics, text);
            }
            Outcome::Independence => {}
        }
        (v.end, v.outcome) = (self.year, Some(outcome));
        self.turmoil.ended.push(v);
    }

    // Nature.

    fn somewhere(&mut self, fits: impl Fn(&World, usize) -> bool) -> Option<usize> {
        let all: Vec<usize> = (0..self.regions.len())
            .filter(|&r| self.regions[r].owner != NONE && fits(self, r))
            .collect();
        (!all.is_empty()).then(|| all[self.rng.below(all.len())])
    }

    fn mountain(&self, r: usize) -> bool {
        let hexes = &self.regions[r].hexes;
        hexes
            .iter()
            .any(|&h| self.hexes[h as usize].terrain == Terrain::Mountain)
    }

    fn wild_nature(&mut self) {
        let x = self.chaos.nature;
        let heat = 1.0 + 0.3 * self.warming.max(0.0);
        let odds: [(f64, Happening); 8] = [
            (0.012, Happening::Volcano),
            (0.15 * heat, Happening::Flood),
            (0.12 * heat, Happening::Storm),
            (0.05, Happening::Locusts),
            (0.03, Happening::CityFire),
            (0.015, Happening::Pandemic),
            (0.0006, Happening::GreatPlague),
            (0.007, Happening::SolarStorm),
        ];
        for (rate, what) in odds {
            if self.rng.f() < rate * x {
                self.act_of_god(None, what);
            }
        }
    }

    /// Sets off a natural event, in one nation or anywhere.
    fn act_of_god(&mut self, who: Option<usize>, what: Happening) {
        let here = |w: &World, r: usize| who.is_none_or(|i| w.regions[r].owner as usize == i);
        let spot = match what {
            Happening::Volcano => self
                .somewhere(|w, r| here(w, r) && w.mountain(r))
                .or_else(|| self.somewhere(here)),
            Happening::Storm => self.somewhere(|w, r| here(w, r) && w.regions[r].coastal),
            Happening::CityFire => {
                let i =
                    who.or_else(|| self.somewhere(here).map(|r| self.regions[r].owner as usize));
                i.map(|i| self.nations[i].capital as usize)
            }
            _ => self.somewhere(here),
        };
        let Some(r) = spot else { return };
        let owner = self.regions[r].owner;
        let tech = self.nations[owner as usize].tech;
        let frail = 1.0 - 0.65 * modernity(tech);
        let force = self.rng.range(0.5, 1.5);
        let place = self.regions[r].name.clone();
        let text = match what {
            Happening::Volcano => {
                self.ruin(r, 0.05 * force * frail, 0.2, 0.15);
                self.turmoil.chill += force;
                format!("saw a volcano erupt in {place}. Ash dims the sun everywhere")
            }
            Happening::Flood => {
                self.ruin(r, 0.004 * force * frail, 0.1 * force, 0.05 * force);
                self.regions[r].harvest *= 1.0 - 0.3 * force * frail;
                format!("was flooded around {place}")
            }
            Happening::Storm => {
                self.ruin(r, 0.003 * force * frail, 0.1 * force, 0.07 * force);
                format!("was hit by a great storm in {place}")
            }
            Happening::Locusts => {
                for j in self.regions[r].neighbors.clone() {
                    self.regions[j as usize].harvest *= 1.0 - 0.3 * force * frail;
                }
                self.regions[r].harvest *= 1.0 - 0.5 * force * frail;
                format!("lost its crops around {place} to pests")
            }
            Happening::CityFire => {
                if has(tech, T::Electricity) && who.is_none() {
                    return;
                }
                self.ruin(r, 0.004 * force, 0.15, 0.2 * force);
                format!("saw a great fire burn through {place}")
            }
            Happening::Pandemic => {
                if !has(tech, T::Railways) && who.is_none() {
                    return;
                }
                let size = 0.09 * force;
                for i in self.living() {
                    let near = i == owner as usize || self.nations[owner as usize].contact[i];
                    if near {
                        self.jolt(i, ShockKind::Pandemic, size, 2.0);
                    }
                }
                "was the first to report a new disease that went around the world".into()
            }
            Happening::GreatPlague => {
                for q in &mut self.regions {
                    q.immunity *= 0.4;
                }
                self.regions[r].plague = 1.9;
                format!("saw a great plague break out in {place}")
            }
            Happening::SolarStorm => {
                for i in self.living() {
                    let t = self.nations[i].tech;
                    if has(t, T::Electricity) {
                        let wired = if has(t, T::Computers) { 0.06 } else { 0.02 };
                        self.jolt(i, ShockKind::Output, wired * force, 1.0);
                    }
                }
                if !has(tech, T::Electricity) {
                    return;
                }
                "lost power when a solar storm hit the grid".into()
            }
            Happening::Drought => {
                for q in self.lands(owner as usize) {
                    if self.rng.f() < 0.33 {
                        self.regions[q].drought = 0.9 + 0.5 * force;
                    }
                }
                "suffers a long drought".into()
            }
            _ => return,
        };
        self.log(owner, EventKind::Disaster, text);
    }

    /// Sets off an event by hand. Events that need rivals do nothing in replays.
    pub fn cause(&mut self, nation: usize, what: Happening) {
        let alive = self.nations.get(nation).is_some_and(|n| n.alive);
        if !alive || (what.needs_rivals() && self.history.is_some()) {
            return;
        }
        let i = nation;
        let at = self.nations[i].capital as usize;
        let hot = |w: &World| {
            let far = |&r: &usize| w.nations[i].capital as usize != r;
            w.lands(i)
                .into_iter()
                .filter(far)
                .max_by(|&a, &b| w.regions[a].unrest.total_cmp(&w.regions[b].unrest))
                .unwrap_or(at)
        };
        match what {
            Happening::War | Happening::HolyWar => {
                let holy = what == Happening::HolyWar;
                let n = &self.nations[i];
                let score = |j: usize| {
                    n.relations[j] - 3.0 * (holy && n.faith != self.nations[j].faith) as u8 as f64
                };
                let foe = self
                    .living()
                    .into_iter()
                    .filter(|&j| j != i && self.can_reach(i, j) && !self.at_war(i as u8, j as u8))
                    .min_by(|&a, &b| score(a).total_cmp(&score(b)));
                if let Some(j) = foe {
                    self.sour(i, j, 0.8);
                    let cause = if holy {
                        WarCause::Faith
                    } else {
                        WarCause::Rivalry
                    };
                    self.go_to_war(i, j, cause);
                }
            }
            Happening::Blocs | Happening::WorldWar => {
                let camps = self.split_world(i);
                if what == Happening::WorldWar {
                    let strongest = |v: &[usize]| {
                        v.iter().copied().max_by(|&a, &b| {
                            let s = |k: usize| self.nations[k].strength();
                            s(a).total_cmp(&s(b))
                        })
                    };
                    if let (Some(a), Some(b)) = (strongest(&camps[0]), strongest(&camps[1])) {
                        self.go_to_war(a, b, WarCause::Rivalry);
                        let id = self.turmoil.conflicts.len() as u32 - 1;
                        for (side, foe) in [(0, b), (1, a)] {
                            for &k in &camps[side] {
                                if k != a && k != b {
                                    self.open_front(k, foe, WarCause::Alliance, id);
                                }
                            }
                        }
                    }
                }
            }
            Happening::NuclearStrike => {
                self.strike(i, 3, u32::MAX);
                for j in self.living() {
                    self.jolt(j, ShockKind::Confidence, 0.35, 2.0);
                }
                self.log(i as u8, EventKind::War, "was hit by nuclear weapons".into());
            }
            Happening::League => self.turmoil.league = 1.0,
            Happening::Assassination => self.assassinate(i),
            Happening::Coup => self.coup(i),
            Happening::Peasants => self.revolt(i, hot(self), RevoltKind::Peasant),
            Happening::Workers => self.revolt(i, hot(self), RevoltKind::Worker),
            Happening::Separatists => self.revolt(i, hot(self), RevoltKind::Separatist),
            Happening::Scramble => self.scramble(i),
            Happening::Zealots => self.revolt(i, hot(self), RevoltKind::Religious),
            Happening::NewFaith => self.found_faith(at),
            Happening::Schism => self.schism(),
            Happening::Secularization => {
                for r in &mut self.regions {
                    for k in 0..UNBELIEF {
                        let gone = 0.6 * r.religion[k];
                        r.religion[k] -= gone;
                        r.religion[UNBELIEF] += gone;
                    }
                }
            }
            Happening::Craze => self.nations[i].hype = 0.3,
            Happening::Crash => self.crash(i, 1.0),
            Happening::Blunder => self.blunder(i),
            Happening::LittleIceAge => self.turmoil.swing -= 1.2,
            _ => self.act_of_god(Some(i), what),
        }
    }

    /// Splits all nations into two alliances around the two strongest and returns them.
    fn split_world(&mut self, first: usize) -> [Vec<usize>; 2] {
        let mut all = self.living();
        all.sort_by(|&a, &b| {
            let s = |k: usize| self.nations[k].strength();
            s(b).total_cmp(&s(a))
        });
        let mut camps = [vec![first], Vec::new()];
        for k in all.into_iter().filter(|&k| k != first) {
            let power = |c: &[usize]| c.iter().map(|&j| self.nations[j].strength()).sum::<f64>();
            let side = (power(&camps[0]) > power(&camps[1])) as usize;
            camps[side].push(k);
        }
        for &a in &camps[0] {
            for &b in &camps[1] {
                self.ally(a, b, false);
                self.sour(a, b, 0.5);
            }
        }
        for c in &camps {
            for (x, &a) in c.iter().enumerate() {
                for &b in &c[..x] {
                    if !self.at_war(a as u8, b as u8) {
                        self.ally(a, b, true);
                    }
                }
            }
        }
        camps
    }
}

impl Nation {
    fn switch_to(&mut self, gov: Gov) {
        self.gov = gov;
        self.gov_age = 0.0;
    }
}
