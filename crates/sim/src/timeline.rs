//! Branching history. A branch stores its decisions and periodic snapshots, so any year can be
//! rebuilt exactly and continued with different choices.

use crate::future::FutureParams;
use crate::policy::{P, POLICIES};
use crate::stats::{self, S};
use crate::turmoil::{Chaos, Happening};
use crate::types::*;
use crate::world::Config;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Something the player changed, at a step.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Decision {
    pub step: u32,
    pub choice: Choice,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub enum Choice {
    /// `None` hands the policy back to the government.
    Policy {
        nation: u8,
        policy: P,
        value: Option<f64>,
    },
    Ai(AiParams),
    Future(FutureParams),
    /// Sets off a disturbance in one nation.
    Shock {
        nation: u8,
        shock: Shock,
    },
    Chaos(Chaos),
    /// Sets off a single event.
    Event {
        nation: u8,
        what: Happening,
    },
}

impl Choice {
    pub fn apply(self, w: &mut World) {
        match self {
            Choice::Policy {
                nation,
                policy,
                value,
            } => w.set_policy(nation, policy, value),
            Choice::Ai(p) => w.ai = p,
            Choice::Future(p) => w.future = p,
            Choice::Chaos(p) => w.chaos = p,
            Choice::Event { nation, what } => w.cause(nation as usize, what),
            Choice::Shock { nation, shock } => {
                if let Some(n) = w.nations.get_mut(nation as usize) {
                    n.shocks.push(shock);
                }
            }
        }
    }
    pub fn describe(self, w: &World) -> String {
        match self {
            Choice::Policy {
                nation,
                policy,
                value,
            } => {
                let name = w
                    .nations
                    .get(nation as usize)
                    .map_or("?", |n| n.name.as_str());
                let d = &POLICIES[policy as usize];
                match value {
                    Some(v) if d.unit.starts_with('%') => {
                        format!("{name}: {} set to {:.1}{}", d.name, v * 100.0, d.unit)
                    }
                    Some(v) => format!("{name}: {} set to {v:.0} {}", d.name, d.unit),
                    None => format!("{name}: {} returned to the government", d.name),
                }
            }
            Choice::Ai(_) => "AI scenario changed".into(),
            Choice::Future(_) => "Future assumptions changed".into(),
            Choice::Chaos(_) => "Role of chance changed".into(),
            Choice::Event { nation, what } => {
                let n = w.nations.get(nation as usize);
                format!("{}: {}", n.map_or("?", |n| n.name.as_str()), what.name())
            }
            Choice::Shock { nation, shock } => {
                let name = w
                    .nations
                    .get(nation as usize)
                    .map_or("?", |n| n.name.as_str());
                let (size, years) = (shock.size * 100.0, shock.years);
                format!(
                    "{name}: {} set to {size:.0}% for {years:.1} years",
                    shock.kind.name()
                )
            }
        }
    }
}

/// Values for one step: nations in order, then the world.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Row {
    pub year: f64,
    pub values: Vec<Option<Vec<f32>>>,
    pub world: Vec<f32>,
}

#[derive(Clone)]
pub struct Branch {
    pub name: String,
    pub parent: Option<usize>,
    pub fork_step: u32,
    pub fork_year: f64,
    pub decisions: Vec<Decision>,
    pub events: Vec<Event>,
    /// Shared with the parent up to the fork.
    pub rows: Vec<Arc<Row>>,
    snapshots: Vec<(u32, Arc<World>)>,
}

#[derive(Clone)]
pub struct Timeline {
    pub config: Config,
    pub branches: Vec<Branch>,
    pub active: usize,
    pub world: World,
    pub step: u32,
}

/// Steps between snapshots.
const SNAP: u32 = 96;

impl Timeline {
    pub fn new(config: Config) -> Self {
        let world = World::new(&config);
        let first = Branch {
            name: "Main".into(),
            parent: None,
            fork_step: 0,
            fork_year: world.year,
            decisions: vec![],
            events: vec![],
            rows: vec![Arc::new(row(&world))],
            snapshots: vec![(0, Arc::new(world.clone()))],
        };
        Self {
            config,
            branches: vec![first],
            active: 0,
            world,
            step: 0,
        }
    }

    pub fn branch(&self) -> &Branch {
        &self.branches[self.active]
    }

    /// Whether the view is at the newest step of the active branch.
    pub fn at_end(&self) -> bool {
        self.step as usize + 1 == self.branch().rows.len()
    }

    /// Moves one step forward, replaying recorded decisions or extending the branch.
    pub fn advance(&mut self) {
        let b = &mut self.branches[self.active];
        self.world.step();
        self.step += 1;
        let events = std::mem::take(&mut self.world.events);
        if self.step as usize == b.rows.len() {
            b.rows.push(Arc::new(row(&self.world)));
            b.events.extend(events);
        }
        if self.step.is_multiple_of(SNAP) && b.snapshots.last().is_none_or(|s| s.0 < self.step) {
            b.snapshots.push((self.step, Arc::new(self.world.clone())));
        }
        apply_at(b, self.step, &mut self.world);
    }

    /// Jumps to a recorded step by loading the nearest snapshot and replaying.
    pub fn seek(&mut self, step: u32) {
        let b = &self.branches[self.active];
        let step = step.min(b.rows.len() as u32 - 1);
        if step == self.step {
            return;
        }
        let i = b.snapshots.partition_point(|s| s.0 <= step) - 1;
        let (at, snap) = &b.snapshots[i];
        if step < self.step || *at > self.step {
            self.step = *at;
            self.world = World::clone(snap);
            apply_at(b, self.step, &mut self.world);
        }
        while self.step < step {
            self.advance();
        }
    }

    pub fn step_at_year(&self, year: f64) -> u32 {
        let rows = &self.branch().rows;
        (rows.partition_point(|r| r.year <= year + 1e-6).max(1) - 1) as u32
    }

    pub fn switch(&mut self, branch: usize) {
        if branch == self.active || branch >= self.branches.len() {
            return;
        }
        let year = self.world.year;
        self.active = branch;
        // Force a reload, since the current state belongs to another branch.
        let (at, snap) = self.branches[branch].snapshots[0].clone();
        self.step = at;
        self.world = World::clone(&snap);
        apply_at(&self.branches[branch], self.step, &mut self.world);
        self.seek(self.step_at_year(year));
    }

    /// Starts a new branch at the current step and makes it active.
    pub fn fork(&mut self, name: String) {
        let b = self.branch();
        let cut = self.step;
        let year = self.world.year;
        let new = Branch {
            name,
            parent: Some(self.active),
            fork_step: cut,
            fork_year: year,
            decisions: b
                .decisions
                .iter()
                .filter(|d| d.step <= cut)
                .cloned()
                .collect(),
            events: b
                .events
                .iter()
                .filter(|e| e.year < year - 1e-9)
                .cloned()
                .collect(),
            rows: b.rows[..=cut as usize].to_vec(),
            snapshots: b.snapshots.iter().filter(|s| s.0 <= cut).cloned().collect(),
        };
        self.branches.push(new);
        self.active = self.branches.len() - 1;
    }

    /// Records a decision now. Changing the past starts a new branch, so nothing is lost.
    /// Returns true if a branch was created.
    pub fn decide(&mut self, choice: Choice) -> bool {
        let fork = !self.at_end();
        if fork {
            let n = self.branches.len();
            self.fork(format!("Branch {n}"));
        }
        let step = self.step;
        let same = |c: &Choice| match (c, &choice) {
            (
                Choice::Policy {
                    nation: a,
                    policy: p,
                    ..
                },
                Choice::Policy {
                    nation: b,
                    policy: q,
                    ..
                },
            ) => a == b && p == q,
            (Choice::Ai(_), Choice::Ai(_))
            | (Choice::Future(_), Choice::Future(_))
            | (Choice::Chaos(_), Choice::Chaos(_)) => true,
            (
                Choice::Shock {
                    nation: a,
                    shock: x,
                },
                Choice::Shock {
                    nation: b,
                    shock: y,
                },
            ) => a == b && x.kind == y.kind,
            _ => false,
        };
        let text = choice.describe(&self.world);
        let year = self.world.year;
        let b = &mut self.branches[self.active];
        // Dragging a slider makes many changes in one step. Keep the last.
        b.decisions.retain(|d| d.step != step || !same(&d.choice));
        b.decisions.push(Decision { step, choice });
        let nation = match choice {
            Choice::Policy { nation, .. }
            | Choice::Shock { nation, .. }
            | Choice::Event { nation, .. } => nation,
            Choice::Ai(_) | Choice::Future(_) | Choice::Chaos(_) => crate::map::NONE,
        };
        let head = text.split(" set to").next().unwrap_or(&text).to_string();
        b.events.retain(|e| {
            !(e.kind == EventKind::Player && e.year == year && e.text.starts_with(&head))
        });
        b.events.push(Event {
            year,
            nation,
            kind: EventKind::Player,
            text,
        });
        choice.apply(&mut self.world);
        fork
    }

    pub fn value(row: &Row, nation: Option<usize>, s: S) -> Option<f64> {
        match nation {
            None => Some(row.world[s as usize] as f64),
            Some(n) => row.values.get(n)?.as_ref().map(|v| v[s as usize] as f64),
        }
    }

    pub fn save(&self, path: &std::path::Path) -> Result<(), String> {
        // Only inputs are stored. Loading replays them, which keeps files tiny.
        let data = Saved {
            config: self.config,
            branches: self
                .branches
                .iter()
                .map(|b| SavedBranch {
                    name: b.name.clone(),
                    parent: b.parent,
                    fork_step: b.fork_step,
                    decisions: b.decisions.clone(),
                    length: b.rows.len() as u32 - 1,
                })
                .collect(),
            active: self.active,
            step: self.step,
        };
        let bytes = postcard::to_stdvec(&data).map_err(|e| e.to_string())?;
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        std::fs::write(path, bytes).map_err(|e| e.to_string())
    }

    /// Rebuilds a saved timeline by replaying it.
    pub fn load(path: &std::path::Path) -> Result<Self, String> {
        let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
        let data: Saved = postcard::from_bytes(&bytes).map_err(|e| e.to_string())?;
        let mut t = Timeline::new(data.config);
        for (i, s) in data.branches.iter().enumerate() {
            if let Some(p) = s.parent {
                if p >= t.branches.len() {
                    return Err("damaged save: unknown parent branch".into());
                }
                t.switch(p);
                t.seek(s.fork_step);
                t.fork(s.name.clone());
            }
            t.branches[i].decisions = s.decisions.clone();
            apply_at(&t.branches[i], t.step, &mut t.world);
            while t.step < s.length {
                t.advance();
            }
        }
        t.switch(data.active);
        t.seek(data.step);
        Ok(t)
    }
}

#[derive(Serialize, Deserialize)]
struct Saved {
    config: Config,
    branches: Vec<SavedBranch>,
    active: usize,
    step: u32,
}

#[derive(Serialize, Deserialize)]
struct SavedBranch {
    name: String,
    parent: Option<usize>,
    fork_step: u32,
    decisions: Vec<Decision>,
    length: u32,
}

fn apply_at(b: &Branch, step: u32, w: &mut World) {
    for d in b.decisions.iter().filter(|d| d.step == step) {
        d.choice.apply(w);
    }
}

fn row(w: &World) -> Row {
    Row {
        year: w.year,
        values: w
            .nations
            .iter()
            .map(|n| n.alive.then(|| n.stats.clone()))
            .collect(),
        world: stats::world(&w.nations),
    }
}
