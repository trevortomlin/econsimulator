//! Side panels and charts.

use crate::theme::{series, TEXT_DIM, WARN};
use crate::App;
use econ_sim::experiments::{MODELS, REFORMS, REFORM_YEAR, WHAT_IFS};
use econ_sim::future::FutureParams;
use econ_sim::history::{History, Scale, MATCHES};
use econ_sim::policy::{Gov, ALL as POLICY_IDS, LOCAL_GROUPS, P, POLICIES};
use econ_sim::rules::{explain, rule_of};
use econ_sim::stats::{Fmt, ALL as STATS, S};
use econ_sim::tech::{self, has, TECHS};
use econ_sim::types::{Shock, ShockKind, CLASSES, GOODS, NC, NG, NW};
use econ_sim::{AiParams, Choice, EventKind, Timeline};
use egui_macroquad::egui::{self, Color32, RichText, Ui};
use egui_plot::{Legend, Line, Plot, PlotPoints, VLine};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tab {
    Overview,
    Policy,
    Ai,
    Tech,
    Events,
    Compare,
    America,
    History,
    Turmoil,
    Stories,
    Builder,
}

impl Tab {
    pub const ALL: [Tab; 11] = [
        Tab::Overview,
        Tab::Policy,
        Tab::Ai,
        Tab::Tech,
        Tab::Events,
        Tab::Compare,
        Tab::America,
        Tab::History,
        Tab::Turmoil,
        Tab::Stories,
        Tab::Builder,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Tab::Overview => "Overview",
            Tab::Policy => "Policies",
            Tab::Ai => "Future",
            Tab::Tech => "Technology",
            Tab::Events => "Events",
            Tab::Compare => "Compare",
            Tab::America => "America",
            Tab::History => "History",
            Tab::Turmoil => "Faith and war",
            Tab::Stories => "Scenarios",
            Tab::Builder => "Your own",
        }
    }
}

pub fn short(x: f64) -> String {
    let a = x.abs();
    match a {
        a if a >= 1e12 => format!("{:.2}T", x / 1e12),
        a if a >= 1e9 => format!("{:.2}B", x / 1e9),
        a if a >= 1e6 => format!("{:.1}M", x / 1e6),
        a if a >= 1e4 => format!("{:.1}K", x / 1e3),
        _ => format!("{x:.0}"),
    }
}

pub fn show(x: f64, f: Fmt) -> String {
    match f {
        Fmt::Count => short(x),
        Fmt::Money => format!("${}", short(x)),
        Fmt::Percent => format!("{:.1}%", x * 100.0),
        Fmt::Number => format!("{x:.2}"),
    }
}

pub fn year_text(y: f64) -> String {
    if y < 0.0 {
        format!("{:.0} BC", -y)
    } else {
        format!("AD {:.0}", y.floor())
    }
}

pub fn dim(s: impl Into<String>) -> RichText {
    RichText::new(s).color(TEXT_DIM)
}

pub fn overview(app: &App, ui: &mut Ui) {
    let w = &app.time.world;
    let row = &app.time.branch().rows[app.time.step as usize];
    let who = app.nation;
    match who {
        None => {
            ui.label(dim(
                "World totals and averages. Pick a nation above, or click one on the map.",
            ));
        }
        Some(i) => {
            let n = &w.nations[i];
            let c = &w.cultures[i];
            ui.label(format!(
                "{} for {:.0} years. {} era. Legitimacy {:.0}%.",
                n.gov.name(),
                n.gov_age,
                tech::ERAS[tech::era_of(n.tech) as usize],
                n.legitimacy * 100.0
            ));
            ui.label(dim(format!(
                "{} culture: thrift {:.0}, openness {:.0}, tradition {:.0}, militarism {:.0} (of 100)",
                c.name,
                c.thrift * 100.0,
                c.openness * 100.0,
                c.tradition * 100.0,
                c.militarism * 100.0
            )));
            if !n.leader.name.is_empty() {
                ui.label(format!(
                    "Led by {}, {:.0} years old. Main faith: {}.",
                    n.leader.name, n.leader.age, w.religions[n.faith as usize]
                ));
            }
            for war in w
                .wars
                .iter()
                .filter(|x| x.attacker as usize == i || x.defender as usize == i)
            {
                let foe = if war.attacker as usize == i {
                    war.defender
                } else {
                    war.attacker
                };
                ui.label(
                    RichText::new(format!(
                        "At war with {} since {}, {} dead",
                        w.nations[foe as usize].name,
                        year_text(war.start),
                        short(war.deaths)
                    ))
                    .color(WARN),
                );
            }
        }
    }
    ui.add_space(4.0);
    egui::Grid::new("stats")
        .num_columns(2)
        .striped(true)
        .spacing([16.0, 3.0])
        .show(ui, |ui| {
            let local = who.is_some_and(|i| app.time.world.nations[i].local.is_some());
            for &s in STATS.iter().filter(|s| local || !s.local()) {
                if let Some(v) = Timeline::value(row, who, s) {
                    ui.label(s.name());
                    ui.monospace(show(v, s.fmt()));
                    ui.end_row();
                }
            }
        });
    let Some(i) = who else { return };
    let n = &w.nations[i];
    let regs: Vec<_> = w.regions.iter().filter(|r| r.owner as usize == i).collect();
    ui.separator();
    ui.strong("People by occupation");
    egui::Grid::new("classes")
        .num_columns(4)
        .striped(true)
        .spacing([14.0, 3.0])
        .show(ui, |ui| {
            for h in ["", "People", "No firm job", "Living"] {
                ui.label(dim(h));
            }
            ui.end_row();
            for (c, name) in CLASSES.iter().enumerate().take(NC) {
                let people: f64 = regs.iter().map(|r| r.pop[c].n).sum();
                let living: f64 = regs
                    .iter()
                    .map(|r| r.pop[c].living * r.pop[c].n)
                    .sum::<f64>()
                    / people.max(1.0);
                ui.label(*name);
                ui.monospace(short(people));
                if c < NW {
                    let l: f64 = regs.iter().map(|r| r.labor[c]).sum();
                    let e: f64 = regs.iter().map(|r| r.employed[c]).sum();
                    ui.monospace(format!("{:.0}%", (1.0 - e / l.max(1.0)).max(0.0) * 100.0));
                } else {
                    ui.label("");
                }
                ui.monospace(format!("{living:.1}x"));
                ui.end_row();
            }
        });
    ui.label(dim("Before industry, people without a firm job farm their own land. Living is income relative to bare subsistence."));
    ui.separator();
    ui.strong("Markets");
    egui::Grid::new("goods")
        .num_columns(4)
        .striped(true)
        .spacing([14.0, 3.0])
        .show(ui, |ui| {
            for h in ["", "Price", "Demand met", "Share of GDP"] {
                ui.label(dim(h));
            }
            ui.end_row();
            for g in (0..NG).filter(|&g| econ_sim::economy::unlocked(n.tech, g)) {
                ui.label(GOODS[g]);
                ui.monospace(format!("{:.2}", n.price[g] / n.price_index));
                ui.monospace(format!("{:.0}%", n.fill[g] * 100.0));
                ui.monospace(format!(
                    "{:.0}%",
                    n.flows.sector[g] / n.flows.gdp.max(1e-9) * 100.0
                ));
                ui.end_row();
            }
        });
    if !n.banks.is_empty() {
        ui.separator();
        let sum = |f: &dyn Fn(&econ_sim::Bank) -> f64| {
            n.banks.iter().map(f).sum::<f64>() / n.flows.gdp.max(1e-9)
        };
        ui.label(format!(
            "{} banks. Loans {:.0}% and bonds {:.0}% of GDP. Credit panic {:.0}%.",
            n.banks.len(),
            sum(&|b| b.loans) * 100.0,
            sum(&|b| b.bonds) * 100.0,
            n.panic * 100.0
        ));
    }
    ui.separator();
    ui.strong("Relations");
    for (j, o) in w.nations.iter().enumerate() {
        if j != i && o.alive && n.contact[j] {
            ui.horizontal(|ui| {
                ui.label(&o.name);
                let r = n.relations[j];
                ui.label(dim(match r {
                    r if r < -0.5 => "hostile",
                    r if r < -0.15 => "tense",
                    r if r < 0.25 => "neutral",
                    r if r < 0.6 => "friendly",
                    _ => "close",
                }));
                if n.pacts >> j & 1 == 1 {
                    ui.label("ally");
                }
            });
        }
    }
}

/// Fixed-width row label, so that the controls beside it line up.
pub fn name_cell(ui: &mut Ui, text: &str) -> egui::Response {
    let layout = egui::Layout::left_to_right(egui::Align::Center);
    ui.allocate_ui_with_layout(egui::vec2(170.0, 18.0), layout, |ui| {
        ui.set_min_width(170.0);
        ui.add(egui::Label::new(text).truncate())
    })
    .inner
}

fn percent(p: P) -> bool {
    POLICIES[p as usize].unit.starts_with('%')
}

pub fn policy(app: &mut App, ui: &mut Ui) {
    let Some(i) = app.nation else {
        ui.label("Pick a nation above, or click one on the map, to see and change its policies.");
        return;
    };
    ui.label(dim(
        "Governments set these themselves. Move a slider to take one over. Changing the past starts a new branch.",
    ));
    ui.checkbox(&mut app.everyone, "Apply my changes to every nation");
    let mut wish: Vec<(P, Option<f64>)> = Vec::new();
    let (tech_bits, now, mine, local) = {
        let n = &app.time.world.nations[i];
        (
            n.tech,
            n.policy.clone(),
            n.overrides.clone(),
            n.local.is_some(),
        )
    };
    ui.horizontal_wrapped(|ui| {
        ui.label("Packages:");
        for (name, note, set) in PACKAGES {
            if ui.button(*name).on_hover_text(*note).clicked() {
                wish.extend(set.iter().map(|&(p, v)| (p, Some(v))));
            }
        }
        for m in MODELS {
            if ui.button(m.name).on_hover_text(m.note).clicked() {
                wish.extend(m.set.iter().map(|&(p, v)| (p, Some(v))));
            }
        }
        if ui.button("Give everything back").clicked() {
            wish.extend(
                POLICY_IDS
                    .iter()
                    .filter(|&&p| mine[p as usize].is_some())
                    .map(|&p| (p, None)),
            );
        }
    });
    ui.horizontal(|ui| {
        ui.label("Find:");
        ui.add(egui::TextEdit::singleline(&mut app.find).desired_width(180.0));
        if !app.find.is_empty() && ui.small_button("clear").clicked() {
            app.find.clear();
        }
    });
    let invented = app.time.world.history.is_none();
    let find = app.find.trim().to_lowercase();
    let fits = |p: P| {
        let d = &POLICIES[p as usize];
        (local || !LOCAL_GROUPS.contains(&d.group))
            && (invented || d.group != "Faith and war")
            && [d.name, d.group, d.note]
                .iter()
                .any(|x| x.to_lowercase().contains(&find))
    };
    let mut groups: Vec<&str> = POLICIES.iter().map(|d| d.group).collect();
    let mut seen = Vec::new();
    groups.retain(|g| {
        !seen.contains(g) && {
            seen.push(*g);
            true
        }
    });
    for group in groups {
        let rows: Vec<P> = POLICY_IDS
            .iter()
            .copied()
            .filter(|&p| POLICIES[p as usize].group == group && fits(p))
            .collect();
        if rows.is_empty() {
            continue;
        }
        let changed = rows.iter().filter(|&&p| mine[p as usize].is_some()).count();
        let title = match changed {
            0 => format!("{group} ({})", rows.len()),
            n => format!("{group} ({}, {n} set by you)", rows.len()),
        };
        // A search opens every group that has a match.
        let open = (!find.is_empty()).then_some(true);
        egui::CollapsingHeader::new(egui::RichText::new(title).strong())
            .id_salt(group)
            .default_open(group == "Taxes")
            .open(open)
            .show(ui, |ui| {
                for p in rows {
                    let d = &POLICIES[p as usize];
                    let locked = d.tech.filter(|&t| !has(tech_bits, t));
                    ui.horizontal(|ui| {
                        ui.set_min_height(20.0);
                        name_cell(ui, d.name).on_hover_ui(|ui| about(ui, p));
                        if let Some(t) = locked {
                            ui.label(dim(format!("needs {}", TECHS[t as usize].name)));
                            return;
                        }
                        let k = if percent(p) { 100.0 } else { 1.0 };
                        let set = mine[p as usize];
                        ui.spacing_mut().slider_width = 90.0;
                        let decimals = match (d.max - d.min) * k {
                            x if x < 0.6 => 3,
                            x if x < 4.0 => 2,
                            x if x < 20.0 => 1,
                            _ => 0,
                        };
                        // The slider rounds its value and reports that as a change, so round it beforehand.
                        let scale = 10f64.powi(decimals as i32);
                        let shown = (set.unwrap_or(now[p as usize]) * k * scale).round() / scale;
                        let mut v = shown;
                        let slider = egui::Slider::new(&mut v, d.min * k..=d.max * k)
                            .max_decimals(decimals)
                            .suffix(if percent(p) { "%" } else { "" });
                        if ui.add(slider).on_hover_ui(|ui| about(ui, p)).changed()
                            && (v - shown).abs() > 1e-9
                        {
                            wish.push((p, Some(v / k)));
                        }
                        if set.is_some()
                            && ui
                                .small_button("auto")
                                .on_hover_text("Hand back to the government")
                                .clicked()
                        {
                            wish.push((p, None));
                        }
                    });
                }
            });
    }
    let nations: Vec<u8> = if app.everyone {
        app.time
            .world
            .nations
            .iter()
            .filter(|n| n.alive)
            .map(|n| n.id)
            .collect()
    } else {
        vec![i as u8]
    };
    for (policy, value) in wish {
        for &nation in &nations {
            app.decide(Choice::Policy {
                nation,
                policy,
                value,
            });
        }
    }
}

/// What a policy is, who decides it and what the model lets it do.
fn about(ui: &mut Ui, p: P) {
    let d = &POLICIES[p as usize];
    ui.set_max_width(420.0);
    ui.label(format!("{} ({})", d.note, d.unit));
    let Some(r) = rule_of(p) else { return };
    let k = if percent(p) { 100.0 } else { 1.0 };
    ui.label(dim(format!(
        "Decided by: {}. US level in 2025: {} {}. Years to take effect: about {:.0}.",
        r.who.to_lowercase(),
        (r.now * k * 1000.0).round() / 1000.0,
        d.unit,
        r.years
    )));
    for line in explain(p) {
        ui.label(dim(format!("- {line}")));
    }
}

type Package = (&'static str, &'static str, &'static [(P, f64)]);

/// Ready-made answers to compare on separate branches.
const PACKAGES: &[Package] = &[
    (
        "Hands off",
        "Low taxes, little welfare, no AI rules.",
        &[
            (P::Ubi, 0.0),
            (P::Unemployment, 0.1),
            (P::MinWage, 0.0),
            (P::AutomationTax, 0.0),
            (P::ComputeTax, 0.0),
            (P::AiSlowdown, 0.0),
            (P::AiOfficeCap, 1.0),
            (P::JobGuarantee, 0.0),
            (P::WealthTax, 0.0),
        ],
    ),
    (
        "Basic income",
        "Everyone gets 25% of average GDP per person, helped by a compute tax.",
        &[(P::Ubi, 0.25), (P::ComputeTax, 0.4), (P::Unemployment, 0.2)],
    ),
    (
        "Public ownership",
        "A public fund buys into all firms, including AI, and pays equal dividends.",
        &[(P::WealthFund, 0.04), (P::ComputeTax, 0.2)],
    ),
    (
        "Share the work",
        "28-hour week, retraining and a job guarantee.",
        &[
            (P::WorkWeek, 28.0),
            (P::Retraining, 0.02),
            (P::JobGuarantee, 0.7),
        ],
    ),
    (
        "Limit AI",
        "Caps on office AI and robots, slow licensing.",
        &[
            (P::AiOfficeCap, 0.25),
            (P::AiPhysicalCap, 0.2),
            (P::AiSlowdown, 0.7),
        ],
    ),
    (
        "Careful AI",
        "Safety tests, liability, human sign-off, one national law and public safety research.",
        &[
            (P::AiTesting, 1.0),
            (P::AiLiability, 0.8),
            (P::HumanSignoff, 0.7),
            (P::AiPatchwork, 0.0),
            (P::AiSafetyMoney, 0.002),
        ],
    ),
    (
        "AI race",
        "No AI rules, tax breaks for data centers and public AI computers.",
        &[
            (P::AiTesting, 0.0),
            (P::AiLiability, 0.0),
            (P::AiDecisions, 0.0),
            (P::HumanSignoff, 0.0),
            (P::DataCenterLimits, 0.0),
            (P::DataCenterBreaks, 0.0015),
            (P::PublicCompute, 0.003),
        ],
    ),
    (
        "End firm subsidies",
        "No aid to farms, factories, chips, energy, exports or data centers.",
        &[
            (P::FarmAid, 0.0),
            (P::ChipAid, 0.0),
            (P::FactoryAid, 0.0),
            (P::FossilAid, 0.0),
            (P::NuclearAid, 0.0),
            (P::ExportAid, 0.0),
            (P::LocalDeals, 0.0),
            (P::SmallFirmAid, 0.0),
            (P::DataCenterBreaks, 0.0),
            (P::GreenSubsidy, 0.0),
        ],
    ),
];

pub fn ai(app: &mut App, ui: &mut Ui) {
    let w = &app.time.world;
    ui.label(format!(
        "World frontier: AI can do about {:.0}% as well as people at thinking tasks and {:.0}% at physical tasks.",
        w.ai_mind * 100.0,
        w.ai_body * 100.0
    ));
    ui.label(dim("AI only starts to grow once some nation discovers Machine Learning. These settings are assumptions, not forecasts."));
    ui.add_space(4.0);
    let mut p = w.ai;
    let mut changed = false;
    ui.strong("Scenario");
    ui.horizontal_wrapped(|ui| {
        for (name, v) in AiParams::PRESETS {
            if ui.selectable_label(p == v, name).clicked() {
                p = v;
                changed = true;
            }
        }
    });
    const NOTES: [&str; 9] = [
        "How fast AI improves at office and professional work.",
        "How fast robots improve at physical work.",
        "The most AI can ever do. Below 100% some tasks always need people.",
        "How quickly firms put capable AI to use.",
        "Price of the compute needed for one job. High costs slow adoption.",
        "Electricity used by compute.",
        "How many new kinds of human tasks appear as old ones are automated.",
        "Share of AI profits that goes only to the owner class.",
        "Share of what automated work earns that owners keep. The rest reaches workers as lower prices and higher pay.",
    ];
    for (i, (name, lo, hi)) in AiParams::FIELDS.iter().enumerate() {
        ui.horizontal(|ui| {
            name_cell(ui, name).on_hover_text(NOTES[i]);
            ui.spacing_mut().slider_width = 110.0;
            let s = egui::Slider::new(p.field(i), *lo..=*hi).max_decimals(2);
            changed |= ui.add(s).on_hover_text(NOTES[i]).changed();
        });
    }
    if let Some(i) = app.nation {
        let n = &app.time.world.nations[i];
        ui.separator();
        ui.strong(format!("Tasks done by machines in {}", n.name));
        egui::Grid::new("auto")
            .num_columns(5)
            .striped(true)
            .spacing([10.0, 3.0])
            .show(ui, |ui| {
                for h in ["", "Laborers", "Skilled", "Clerical", "Prof."] {
                    ui.label(dim(h));
                }
                ui.end_row();
                for (good, row) in GOODS.iter().zip(&n.automation) {
                    ui.label(*good);
                    for x in row {
                        ui.monospace(format!("{:.0}%", x * 100.0));
                    }
                    ui.end_row();
                }
            });
    }
    if changed {
        app.decide(Choice::Ai(p));
    }

    let w = &app.time.world;
    ui.separator();
    ui.strong("Energy, space and bodies");
    ui.label(dim(format!(
        "Clean energy costs {:.0}% as much as fossil energy. A kilogram to orbit costs ${:.0}.",
        w.frontier.clean_cost * 100.0,
        w.frontier.launch_cost
    )));
    let mut f = w.future;
    let mut moved = false;
    for (i, (name, lo, hi, note)) in FutureParams::FIELDS.iter().enumerate() {
        ui.horizontal(|ui| {
            name_cell(ui, name).on_hover_text(*note);
            ui.spacing_mut().slider_width = 110.0;
            let mut v = (f.get(i) * 1e4).round() / 1e4;
            let s = egui::Slider::new(&mut v, *lo..=*hi).max_decimals(4);
            if ui.add(s).on_hover_text(*note).changed() {
                f.set(i, v);
                moved = true;
            }
        });
    }
    if moved {
        app.decide(Choice::Future(f));
    }
}

/// Shocks to set off, and how well a replay follows the record.
pub fn history(app: &mut App, ui: &mut Ui) {
    ui.strong("Set off a shock");
    match app.nation {
        None => {
            ui.label("Pick a nation first.");
        }
        Some(i) => {
            ui.label(dim(format!("Hits {} now and fades over time.", app.who())));
            ui.horizontal(|ui| {
                ui.label("Strength");
                ui.add(egui::Slider::new(&mut app.shock_scale, 0.25..=3.0).suffix("x"));
            });
            let mut hit = None;
            ui.horizontal_wrapped(|ui| {
                for (kind, name, size, years) in ShockKind::ALL {
                    let size = size * app.shock_scale;
                    let tip = format!("{:.0}% at first, gone after {years} years", size * 100.0);
                    if ui.button(name).on_hover_text(tip).clicked() {
                        hit = Some(Shock {
                            kind,
                            size,
                            years,
                            age: 0.0,
                        });
                    }
                }
            });
            if let Some(shock) = hit {
                app.decide(Choice::Shock {
                    nation: i as u8,
                    shock,
                });
            }
        }
    }
    ui.separator();
    let Some(h) = app.time.config.history else {
        ui.label("To replay a real period next to the record, press New and pick one under Real history.");
        return;
    };
    ui.strong(h.name());
    let today = h == History::Today;
    ui.label(dim(if today {
        "Starts from America's 2025 numbers and rules. Bad luck is random. Dashed lines in the charts are forecasts by the Congressional Budget Office."
    } else {
        "The map is invented, the policies and shocks are real and dated. Dashed lines in the charts are the record."
    }));
    let (_, end) = h.span();
    if app.time.world.year < end && ui.button(format!("Run to {end:.0}")).clicked() {
        app.goal = Some(end);
    }
    ui.add_space(4.0);
    if today {
        reforms(app, ui, end);
        return;
    }
    if WHAT_IFS.iter().any(|x| x.period == h) {
        ui.strong("What if");
    }
    let mut pick = None;
    ui.horizontal_wrapped(|ui| {
        for x in WHAT_IFS.iter().filter(|x| x.period == h) {
            if ui.button(x.name).on_hover_text(x.note).clicked() {
                pick = Some(x);
            }
        }
    });
    if let Some(x) = pick {
        x.run(&mut app.time, end);
    }
    ui.add_space(4.0);
    ui.strong("Match with the record");
    ui.label(dim(
        "Gap is the typical distance from the real value. Moves is how well yearly changes line up, from -1 to 1.",
    ));
    let rows = app.time.branch().rows.len();
    let key = (app.time.active, rows);
    if app.scores.as_ref().is_none_or(|s| s.0 != key)
        && (rows % 12 == 1 || app.scores.is_none() || !app.playing)
    {
        app.scores = Some((key, h.compare(app.time.branch())));
    }
    let Some((_, scores)) = &app.scores else {
        return;
    };
    egui::Grid::new("scores")
        .num_columns(3)
        .striped(true)
        .spacing([12.0, 4.0])
        .show(ui, |ui| {
            for t in ["", "Gap", "Moves"] {
                ui.label(dim(t));
            }
            ui.end_row();
            for s in scores {
                name_cell(ui, s.stat.name()).on_hover_text(s.stat.name());
                ui.monospace(match s.scale {
                    Scale::Index => format!("{:.0} of 100", s.error),
                    Scale::Level => show(s.error, s.stat.fmt()),
                });
                ui.monospace(format!("{:+.2}", s.moves));
                ui.end_row();
            }
        });
}

/// Laws that can change in America today, by who passes them.
fn reforms(app: &mut App, ui: &mut Ui, end: f64) {
    ui.label(dim(format!(
        "Each button changes the law in {REFORM_YEAR:.0} and runs a new branch to {end:.0}."
    )));
    let mut pick = None;
    let mut level = "";
    for r in REFORMS {
        if r.level != level {
            level = r.level;
            ui.add_space(4.0);
            ui.strong(if level == "All" { "All levels" } else { level });
            ui.horizontal_wrapped(|ui| {
                for r in REFORMS.iter().filter(|r| r.level == level) {
                    if ui.button(r.name).on_hover_text(r.note).clicked() {
                        pick = Some(r);
                    }
                }
            });
        }
    }
    if let Some(r) = pick {
        r.run(&mut app.time, end);
    }
}

/// The real values for a statistic, scaled to meet the simulated line where the data starts.
fn record(app: &App, s: S) -> Option<Vec<[f64; 2]>> {
    let h = app.time.config.history?;
    if app.nation != Some(0) {
        return None;
    }
    let m = MATCHES.iter().find(|m| m.stat == s)?;
    let data = h.data(m.series);
    let first = *data.first()?;
    let rows = &app.time.branches[0].rows;
    let k = match m.scale {
        Scale::Level => 1.0,
        Scale::Index => {
            let at = rows
                .partition_point(|r| r.year < first.0 + 0.5)
                .min(rows.len() - 1);
            Timeline::value(&rows[at], Some(0), s)? / first.1
        }
    };
    // Yearly averages belong in the middle of their year.
    Some(data.iter().map(|&(y, v)| [y + 0.5, v * k]).collect())
}

pub fn technology(app: &App, ui: &mut Ui) {
    let w = &app.time.world;
    let Some(i) = app.nation else {
        ui.label("Pick a nation to see its technology.");
        return;
    };
    let n = &w.nations[i];
    match n.researching {
        Some(t) => {
            let t = &TECHS[t as usize];
            ui.label(format!(
                "Researching {} ({:.0}%)",
                t.name,
                (n.progress / t.cost * 100.0).min(99.0)
            ));
        }
        None => {
            ui.label(format!(
                "General progress beyond the tree: {:.1} steps",
                n.frontier
            ));
        }
    }
    let mut era = u8::MAX;
    for &t in tech::ALL {
        let d = &TECHS[t as usize];
        if d.era != era {
            era = d.era;
            ui.add_space(6.0);
            ui.strong(tech::ERAS[era as usize]);
        }
        let known = has(n.tech, t);
        let mark = if known {
            "[x]"
        } else if tech::available(n.tech, t) {
            "[ ]"
        } else {
            " - "
        };
        let holders = w
            .nations
            .iter()
            .filter(|o| o.alive && has(o.tech, t))
            .count();
        ui.horizontal(|ui| {
            ui.monospace(mark);
            let text = RichText::new(d.name);
            ui.label(if known { text } else { text.color(TEXT_DIM) })
                .on_hover_text(d.note);
            ui.label(dim(format!("{holders} nations")));
        });
    }
}

pub fn events(app: &mut App, ui: &mut Ui) {
    const KINDS: [(EventKind, &str); 7] = [
        (EventKind::Player, "Decisions"),
        (EventKind::War, "War"),
        (EventKind::Politics, "Politics"),
        (EventKind::Finance, "Finance"),
        (EventKind::Tech, "Technology"),
        (EventKind::Explore, "Exploration"),
        (EventKind::Disaster, "Disasters"),
    ];
    ui.horizontal_wrapped(|ui| {
        for (i, (_, name)) in KINDS.iter().enumerate() {
            ui.toggle_value(&mut app.kinds[i], *name);
        }
    });
    let w = &app.time.world;
    let shown = app
        .time
        .branch()
        .events
        .iter()
        .rev()
        .filter(|e| e.year <= w.year)
        .filter(|e| {
            app.nation
                .is_none_or(|n| e.nation as usize == n || e.kind == EventKind::Player)
        })
        .filter(|e| {
            KINDS
                .iter()
                .position(|k| k.0 == e.kind)
                .is_some_and(|i| app.kinds[i])
        })
        .take(200);
    let mut any = false;
    for e in shown {
        any = true;
        let who = match w.nations.get(e.nation as usize) {
            Some(n) if e.kind != EventKind::Player => n.name.as_str(),
            _ => "",
        };
        ui.horizontal_wrapped(|ui| {
            ui.monospace(year_text(e.year));
            ui.label(format!("{who} {}", e.text).trim().to_string());
        });
    }
    if !any {
        ui.label(dim("Nothing recorded yet for this selection."));
    }
}

pub fn compare(app: &App, ui: &mut Ui) {
    const ROWS: [S; 14] = [
        S::GdpPerHead,
        S::RealWage,
        S::LaborerWage,
        S::OfficeWage,
        S::Unemployment,
        S::OfficeUnemployment,
        S::Gini,
        S::LaborShare,
        S::LivingBottom,
        S::Unrest,
        S::Inflation,
        S::DebtRatio,
        S::AiOffice,
        S::Population,
    ];
    let year = app.time.world.year;
    ui.label(dim(format!(
        "All branches in {}, for {}. Branches that have not reached this year are blank.",
        year_text(year),
        app.who()
    )));
    egui::ScrollArea::horizontal().show(ui, |ui| {
        egui::Grid::new("compare")
            .striped(true)
            .spacing([14.0, 4.0])
            .show(ui, |ui| {
                ui.label("");
                for (i, b) in app.time.branches.iter().enumerate() {
                    ui.horizontal(|ui| {
                        swatch(ui, series(i));
                        ui.label(&b.name);
                    });
                }
                ui.end_row();
                for s in ROWS {
                    name_cell(ui, s.name()).on_hover_text(s.name());
                    for b in &app.time.branches {
                        let i = b.rows.partition_point(|r| r.year <= year + 1e-6);
                        let row = b.rows[..i].last().filter(|r| year - r.year < 1.01);
                        let v = row.and_then(|r| Timeline::value(r, app.nation, s));
                        ui.monospace(v.map_or(String::new(), |v| show(v, s.fmt())));
                    }
                    ui.end_row();
                }
            });
    });
    ui.add_space(6.0);
    for (i, b) in app.time.branches.iter().enumerate() {
        let Some(p) = b.parent else { continue };
        ui.horizontal_wrapped(|ui| {
            swatch(ui, series(i));
            ui.strong(&b.name);
            ui.label(dim(format!(
                "split from {} in {}",
                app.time.branches[p].name,
                year_text(b.fork_year)
            )));
        });
        let after: Vec<_> = b
            .decisions
            .iter()
            .filter(|d| d.step >= b.fork_step)
            .collect();
        // The same policy set in many nations reads better as one line.
        let mut lines: Vec<(String, String, usize)> = Vec::new();
        for d in after {
            let text = d.choice.describe(&app.time.world);
            let (who, what) = text.split_once(": ").unwrap_or(("", &text));
            match lines.iter_mut().find(|l| l.1 == what) {
                Some(l) => l.2 += 1,
                None => lines.push((who.into(), what.into(), 1)),
            }
        }
        for (who, what, n) in lines.iter().take(12) {
            ui.label(match n {
                1 if who.is_empty() => format!("   {what}"),
                1 => format!("   {who}: {what}"),
                n => format!("   {n} nations: {what}"),
            });
        }
        if lines.len() > 12 {
            ui.label(dim(format!("   and {} more", lines.len() - 12)));
        }
    }
}

fn swatch(ui: &mut Ui, c: Color32) {
    let (r, _) = ui.allocate_exact_size(egui::vec2(10.0, 10.0), egui::Sense::hover());
    ui.painter().rect_filled(r, 2.0, c);
}

/// One line per branch for the chosen statistic.
pub fn chart(app: &mut App, ui: &mut Ui, slot: usize, size: egui::Vec2) {
    ui.vertical(|ui| {
        ui.set_width(size.x);
        egui::ComboBox::from_id_salt(("stat", slot))
            .selected_text(app.charts[slot].name())
            .width(size.x.min(280.0))
            .height(420.0)
            .show_ui(ui, |ui| {
                let local = app.time.config.history == Some(History::Today);
                for &s in STATS.iter().filter(|s| local || !s.local()) {
                    ui.selectable_value(&mut app.charts[slot], s, s.name());
                }
            });
        let s = app.charts[slot];
        let now = app.time.world.year;
        let from = app.span.map_or(f64::NEG_INFINITY, |y| now - y);
        let mut lines = Vec::new();
        for (i, b) in app.time.branches.iter().enumerate() {
            let start = b.rows.partition_point(|r| r.year < from);
            // Limit points so that long histories stay cheap to draw.
            let every = ((b.rows.len() - start) / 500).max(1);
            let points: Vec<[f64; 2]> = b.rows[start..]
                .iter()
                .enumerate()
                .filter(|(k, _)| k % every == 0)
                .filter_map(|(_, r)| Timeline::value(r, app.nation, s).map(|v| [r.year, v]))
                .collect();
            let active = i == app.time.active;
            lines.push(
                Line::new(PlotPoints::from(points))
                    .name(&b.name)
                    .color(series(i))
                    .width(if active { 2.2_f32 } else { 1.6 }),
            );
        }
        if let Some(points) = record(app, s) {
            let points: Vec<[f64; 2]> = points.into_iter().filter(|p| p[0] >= from).collect();
            lines.push(
                Line::new(PlotPoints::from(points))
                    .name(if app.time.config.history == Some(History::Today) {
                        "Forecast"
                    } else {
                        "Record"
                    })
                    .color(TEXT_DIM)
                    .style(egui_plot::LineStyle::dashed_dense())
                    .width(1.8_f32),
            );
        }
        let many = lines.len() > 1;
        let f = s.fmt();
        let mut plot = Plot::new(("plot", slot))
            .height(size.y - 30.0)
            .width(size.x)
            .allow_drag(false)
            .allow_zoom(false)
            .allow_scroll(false)
            .allow_boxed_zoom(false)
            .auto_bounds(true)
            .link_cursor("years", [true, false])
            .y_axis_formatter(move |m, _| show(m.value, f))
            .x_axis_formatter(|m, _| {
                if m.value < 0.0 {
                    format!("{:.0} BC", -m.value)
                } else {
                    format!("{:.0}", m.value)
                }
            })
            .label_formatter(move |name, p| {
                format!("{name}\n{}\n{}", year_text(p.x), show(p.y, f))
            });
        if many {
            plot = plot.legend(
                Legend::default()
                    .position(egui_plot::Corner::LeftTop)
                    .background_alpha(0.5),
            );
        }
        plot.show(ui, |p| {
            for l in lines {
                p.line(l);
            }
            p.vline(VLine::new(now).color(TEXT_DIM).width(1.0_f32));
        });
    });
}

pub fn nation_picker(app: &mut App, ui: &mut Ui) {
    let names: Vec<(usize, String, Gov)> = app
        .time
        .world
        .nations
        .iter()
        .enumerate()
        .filter(|(_, n)| n.alive)
        .map(|(i, n)| (i, n.name.clone(), n.gov))
        .collect();
    egui::ComboBox::from_id_salt("nation")
        .selected_text(app.who())
        .width(200.0)
        .show_ui(ui, |ui| {
            ui.selectable_value(&mut app.nation, None, "Whole world");
            for (i, name, gov) in names {
                ui.selectable_value(
                    &mut app.nation,
                    Some(i),
                    format!("{name} ({})", gov.name().to_lowercase()),
                );
            }
        });
}
