//! Faiths, alliances, wars and rebellions, the role of chance, and ready-made stories.

use crate::panels::{dim, short, year_text};
use crate::theme::WARN;
use crate::App;
use econ_sim::scenarios::{Base, Scenario, SCENARIOS};
use econ_sim::turmoil::{Chaos, Happening, UNBELIEF};
use econ_sim::{Choice, World, NRELIGION};
use egui_macroquad::egui::{self, RichText, Ui};

pub fn show(app: &mut App, ui: &mut Ui) {
    let invented = app.time.world.history.is_none();
    if invented {
        faiths(&app.time.world, ui);
        alliances(&app.time.world, ui);
        fights(&app.time.world, ui);
        chance(app, ui);
    } else {
        ui.label(dim(
            "Replays take their wars from the record, so only nature and markets can be stirred here.",
        ));
    }
    events(app, ui, invented);
}

fn faiths(w: &World, ui: &mut Ui) {
    let mut size = [0.0; NRELIGION];
    for r in w.regions.iter() {
        for (x, y) in size.iter_mut().zip(r.religion) {
            *x += y as f64 * r.people();
        }
    }
    let all: f64 = size.iter().sum::<f64>().max(1.0);
    ui.strong("Faiths");
    egui::Grid::new("faiths")
        .num_columns(5)
        .striped(true)
        .spacing([12.0, 3.0])
        .show(ui, |ui| {
            for h in ["", "Followers", "Zeal", "Learning", "Main faith of"] {
                ui.label(dim(h));
            }
            ui.end_row();
            for (k, x) in size.iter().enumerate().filter(|x| *x.1 / all > 0.001) {
                let f = w.turmoil.faiths[k];
                let homes: Vec<&str> = w
                    .nations
                    .iter()
                    .filter(|n| n.alive && k > 0 && n.faith as usize == k)
                    .map(|n| n.name.as_str())
                    .collect();
                ui.label(&w.religions[k]);
                ui.monospace(format!("{:.0}%", x / all * 100.0));
                let organized = k > 0 && k != UNBELIEF;
                for v in [f.zeal, f.learning] {
                    ui.monospace(if organized {
                        format!("{:.0}", v * 100.0)
                    } else {
                        String::new()
                    });
                }
                ui.label(homes.join(", "));
                ui.end_row();
            }
        });
    ui.separator();
}

fn alliances(w: &World, ui: &mut Ui) {
    ui.strong("Leaders and allies");
    egui::Grid::new("leaders")
        .num_columns(4)
        .striped(true)
        .spacing([12.0, 3.0])
        .show(ui, |ui| {
            for h in ["", "Leader", "Hawkish", "Allies"] {
                ui.label(dim(h));
            }
            ui.end_row();
            for n in w.nations.iter().filter(|n| n.alive) {
                let allies: Vec<&str> = w
                    .nations
                    .iter()
                    .filter(|o| n.pacts >> o.id & 1 == 1)
                    .map(|o| o.name.as_str())
                    .collect();
                ui.label(&n.name);
                ui.label(format!("{}, {:.0}", n.leader.name, n.leader.age));
                ui.monospace(format!("{:.0}", n.leader.hawk * 100.0));
                ui.label(allies.join(", "));
                ui.end_row();
            }
        });
    if w.turmoil.league > 0.05 {
        ui.label(format!(
            "A peace league holds {:.0}% of its first trust.",
            w.turmoil.league * 100.0
        ));
    }
    ui.separator();
}

fn fights(w: &World, ui: &mut Ui) {
    let name = |i: usize| w.nations[i].name.as_str();
    ui.strong("Wars");
    let mut quiet = true;
    for c in w.turmoil.conflicts.iter().rev().filter(|c| c.end == 0.0) {
        quiet = false;
        let who: Vec<&str> = (0..w.nations.len())
            .filter(|&i| c.members >> i & 1 == 1)
            .map(name)
            .collect();
        let title = if c.world > 0 {
            format!("World war {}", c.world)
        } else {
            "War".into()
        };
        ui.label(
            RichText::new(format!(
                "{title} {}, since {}: {}. {} dead",
                c.cause.why(),
                year_text(c.start),
                who.join(", "),
                short(c.deaths)
            ))
            .color(WARN),
        );
    }
    for r in &w.turmoil.revolts {
        quiet = false;
        let mut text = format!(
            "{}: {} since {}, {:.0}% of the way to victory",
            name(r.nation as usize),
            r.kind.name(),
            year_text(r.start),
            r.strength.clamp(0.0, 1.0) * 100.0
        );
        if let Some(b) = r.backer {
            text += &format!(", armed by {}", name(b as usize));
        }
        ui.label(RichText::new(text).color(WARN));
    }
    if quiet {
        ui.label("None now.");
    }
    let t = &w.turmoil;
    let worlds = t.conflicts.iter().map(|c| c.world).max().unwrap_or(0);
    ui.label(dim(format!(
        "So far: wars {}, world wars {worlds}, rebellions {}, coups {}, leaders killed {}, crazes {}.",
        t.conflicts.len(),
        t.ended.len() + t.revolts.len(),
        t.coups,
        t.assassinations,
        t.crazes
    )));
    ui.separator();
}

fn chance(app: &mut App, ui: &mut Ui) {
    ui.strong("Role of chance");
    ui.label(dim("1 is normal. 0 turns a source off."));
    let mut c = app.time.world.chaos;
    let mut changed = false;
    for (i, (name, note)) in Chaos::FIELDS.iter().enumerate() {
        ui.horizontal(|ui| {
            crate::panels::name_cell(ui, name).on_hover_text(*note);
            ui.spacing_mut().slider_width = 110.0;
            let s = egui::Slider::new(c.field(i), 0.0..=5.0).max_decimals(1);
            changed |= ui.add(s).on_hover_text(*note).changed();
        });
    }
    if changed {
        app.decide(Choice::Chaos(c));
    }
    ui.separator();
}

fn events(app: &mut App, ui: &mut Ui, invented: bool) {
    ui.strong("Set off an event");
    let Some(i) = app.nation else {
        ui.label("Pick a nation first.");
        return;
    };
    ui.label(dim(format!("Starts in {} now.", app.who())));
    let mut hit = None;
    ui.horizontal_wrapped(|ui| {
        for (what, name, note) in Happening::ALL {
            let fits = invented || !what.needs_rivals();
            if fits && ui.button(name).on_hover_text(note).clicked() {
                hit = Some(what);
            }
        }
    });
    if let Some(what) = hit {
        app.decide(Choice::Event {
            nation: i as u8,
            what,
        });
    }
}

/// Lists every scenario. A click plays it next to the same world without it.
pub fn stories(app: &mut App, ui: &mut Ui) {
    ui.label(dim(
        "Each story plays in its own world with the present seed, next to the same world where it does not happen. Charts show both branches, and the Compare tab puts them side by side.",
    ));
    let mut pick: Option<&'static Scenario> = None;
    for base in Base::ALL {
        ui.add_space(6.0);
        ui.heading(base.name());
        let mut group = "";
        for x in SCENARIOS.iter().filter(|x| x.base == base) {
            if x.group == group {
                continue;
            }
            group = x.group;
            ui.strong(group);
            ui.horizontal_wrapped(|ui| {
                let same = |y: &&Scenario| y.base == base && y.group == group;
                for y in SCENARIOS.iter().filter(same) {
                    if ui.button(y.name).on_hover_text(y.note).clicked() {
                        pick = Some(y);
                    }
                }
            });
        }
    }
    if let Some(x) = pick {
        app.story = Some(x);
        app.pending = Some(x.base.config(app.time.config.seed));
        app.pending_shown = false;
    }
}
