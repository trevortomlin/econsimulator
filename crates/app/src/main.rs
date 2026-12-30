//! Desktop app for the economy simulator.
//!
//! Options, mostly for scripted runs: `--seed N`, `--start stone|industrial|modern|ai`,
//! `--history gilded|depression|postwar|recent|today|britain|germany|japan|russia`, `--preset N`, `--run-to YEAR`,
//! `--layer NAME`, `--tab NAME`, `--nation N`, `--story NAME`, `--demo`,
//! `--build` (runs the example in the tab for stories of your own),
//! `--screenshot FILE` (draws a few frames, saves a picture and exits).

mod america;
mod builder;
mod map_view;
mod panels;
mod theme;
mod turmoil;

use econ_sim::history::{History, Score};
use econ_sim::map::{NONE, NO_REGION};
use econ_sim::policy::P;
use econ_sim::scenarios::{Scenario, SCENARIOS};
use econ_sim::stats::S;
use econ_sim::types::CLASSES;
use econ_sim::{AiParams, Choice, Config, Start, Timeline};
use egui_macroquad::egui::{self, Key, RichText};
use macroquad::prelude::*;
use map_view::{Layer, MapView};
use panels::{short, year_text, Tab};
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// Time per frame the simulation may use while playing.
const BUDGET: Duration = Duration::from_millis(12);
const SPEEDS: [(&str, f64); 6] = [
    ("1 yr/s", 1.0),
    ("5 yr/s", 5.0),
    ("25 yr/s", 25.0),
    ("100 yr/s", 100.0),
    ("500 yr/s", 500.0),
    ("Max", f64::INFINITY),
];

pub struct App {
    time: Timeline,
    map: MapView,
    tab: Tab,
    nation: Option<usize>,
    charts: [S; 3],
    /// Years shown in charts. `None` shows everything.
    span: Option<f64>,
    everyone: bool,
    /// Text typed to search the policies.
    find: String,
    kinds: [bool; 7],
    playing: bool,
    speed: usize,
    owed: f64,
    scrub: Option<f64>,
    notice: Option<(String, f64)>,
    setup: Option<Config>,
    pending: Option<Config>,
    pending_shown: bool,
    /// Year to run to at full speed.
    goal: Option<f64>,
    /// Scenario to play once its world is built.
    story: Option<&'static Scenario>,
    shock_scale: f64,
    builder: builder::Builder,
    /// Match with the record, and the branch and length it was computed for.
    scores: Option<((usize, usize), Vec<Score>)>,
}

impl App {
    /// Whether the chosen nation keeps track of its own states, Congress and people.
    fn has_states(&self) -> bool {
        self.nation
            .is_some_and(|i| self.time.world.nations[i].local.is_some())
    }

    fn new(cfg: Config) -> Self {
        let time = Timeline::new(cfg);
        let map = MapView::new(&time.world);
        let ai = cfg.start == Start::AiEra;
        Self {
            map,
            tab: if cfg.history.is_some() {
                Tab::History
            } else {
                Tab::Overview
            },
            nation: Some(0),
            charts: if cfg.history == Some(History::Today) {
                [S::GdpPerHead, S::DebtRatio, S::Rent]
            } else if cfg.history.is_some() {
                [S::GdpPerHead, S::Unemployment, S::PriceLevel]
            } else if ai {
                [S::GdpPerHead, S::OfficeUnemployment, S::Gini]
            } else {
                [S::Population, S::GdpPerHead, S::Gini]
            },
            span: None,
            everyone: ai && cfg.history.is_none(),
            find: String::new(),
            kinds: [true, true, true, true, true, false, true],
            playing: false,
            speed: if cfg.start == Start::StoneAge { 3 } else { 1 },
            owed: 0.0,
            scrub: None,
            notice: None,
            setup: None,
            pending: None,
            pending_shown: false,
            goal: None,
            story: None,
            shock_scale: 1.0,
            builder: Default::default(),
            scores: None,
            time,
        }
    }

    /// Plays a scenario next to the same world without it.
    fn tell(&mut self, x: &'static Scenario) {
        let end = x.base.split() + x.base.horizons()[1];
        self.time.switch(0);
        self.time.seek(u32::MAX);
        while self.time.world.year < end - 1e-6 {
            self.time.advance();
        }
        x.run(&mut self.time, end);
        self.span = Some(50.0);
        self.playing = false;
        self.say(x.note);
    }

    fn who(&self) -> String {
        match self.nation {
            None => "Whole world".into(),
            Some(i) => self.time.world.nations[i].name.clone(),
        }
    }

    fn say(&mut self, text: impl Into<String>) {
        self.notice = Some((text.into(), get_time() + 5.0));
    }

    fn decide(&mut self, c: Choice) {
        if self.time.decide(c) {
            let b = self.time.branch().name.clone();
            self.say(format!(
                "You changed the past, so this continues as \"{b}\"."
            ));
        }
    }

    fn tick(&mut self) {
        if self.nation.is_some_and(|i| {
            i >= self.time.world.nations.len() || !self.time.world.nations[i].alive
        }) {
            self.nation = None;
        }
        if let Some(goal) = self.goal {
            let start = Instant::now();
            while self.time.world.year < goal - 1e-6 && start.elapsed() < BUDGET {
                self.time.advance();
            }
            if self.time.world.year >= goal - 1e-6 {
                self.goal = None;
            }
            return;
        }
        if !self.playing {
            return;
        }
        let speed = SPEEDS[self.speed].1;
        self.owed = (self.owed + speed * get_frame_time() as f64).min(speed * 0.25);
        let start = Instant::now();
        while self.owed > 0.0 && start.elapsed() < BUDGET {
            let before = self.time.world.year;
            self.time.advance();
            self.owed -= self.time.world.year - before;
        }
    }

    fn save_path() -> PathBuf {
        PathBuf::from("saves/world.sav")
    }
}

fn top_bar(app: &mut App, ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(year_text(app.time.world.year))
                .size(20.0)
                .strong(),
        );
        let label = if app.playing { "Pause" } else { "Play" };
        if ui.button(label).on_hover_text("Space").clicked() {
            app.playing = !app.playing;
        }
        if ui
            .button("Step")
            .on_hover_text("Advance one step")
            .clicked()
        {
            app.playing = false;
            app.time.advance();
        }
        egui::ComboBox::from_id_salt("speed")
            .selected_text(SPEEDS[app.speed].0)
            .width(80.0)
            .show_ui(ui, |ui| {
                for (i, (n, _)) in SPEEDS.iter().enumerate() {
                    ui.selectable_value(&mut app.speed, i, *n);
                }
            });
        ui.separator();
        let names: Vec<String> = app.time.branches.iter().map(|b| b.name.clone()).collect();
        let mut pick = app.time.active;
        egui::ComboBox::from_id_salt("branch")
            .selected_text(&names[pick])
            .show_ui(ui, |ui| {
                for (i, n) in names.iter().enumerate() {
                    ui.selectable_value(&mut pick, i, n);
                }
            });
        if pick != app.time.active {
            app.time.switch(pick);
        }
        if ui
            .button("New branch here")
            .on_hover_text("Copy history up to now and continue separately")
            .clicked()
        {
            let n = app.time.branches.len();
            app.time.fork(format!("Branch {n}"));
        }
        let active = app.time.active;
        ui.add(
            egui::TextEdit::singleline(&mut app.time.branches[active].name).desired_width(120.0),
        )
        .on_hover_text("Rename this branch");
        ui.separator();
        if ui.button("New world").clicked() {
            app.setup = Some(app.time.config);
        }
        if ui.button("Save").clicked() {
            let r = app.time.save(&App::save_path());
            app.say(match r {
                Ok(()) => format!("Saved to {}", App::save_path().display()),
                Err(e) => format!("Could not save: {e}"),
            });
        }
        if ui
            .button("Load")
            .on_hover_text("Replays the saved history, which can take a while")
            .clicked()
        {
            match Timeline::load(&App::save_path()) {
                Ok(t) => {
                    app.time = t;
                    app.map.reset(&app.time.world);
                    app.playing = false;
                }
                Err(e) => app.say(format!("Could not load: {e}")),
            }
        }
    });
    ui.horizontal(|ui| {
        let rows = &app.time.branch().rows;
        let (first, last) = (rows[0].year, rows[rows.len() - 1].year);
        let mut at = app.scrub.unwrap_or(app.time.world.year);
        ui.spacing_mut().slider_width = (ui.available_width() - 20.0).max(100.0);
        let slider = egui::Slider::new(&mut at, first..=last.max(first + 0.01)).show_value(false);
        let r = ui
            .add(slider)
            .on_hover_text("Drag to rewind. Change a policy in the past to branch.");
        if r.dragged() || r.changed() {
            app.scrub = Some(at);
            app.playing = false;
        }
        if app.scrub.is_some() && !r.dragged() {
            let step = app.time.step_at_year(at);
            app.time.seek(step);
            app.scrub = None;
        }
    });
}

fn hover_card(app: &App, ui: &mut egui::Ui, hex: usize) {
    let w = &app.time.world;
    let h = &w.hexes[hex];
    let water = if h.river { ", river" } else { "" };
    ui.label(format!("{}{water}", h.terrain.name()));
    let found: Vec<String> = [
        ("ore", h.ore),
        ("coal", h.coal),
        ("oil", h.oil),
        ("precious metal", h.precious),
    ]
    .iter()
    .filter(|x| x.1 > 0.05)
    .map(|x| x.0.to_string())
    .collect();
    if !found.is_empty() {
        ui.label(format!("Deposits: {}", found.join(", ")));
    }
    if h.region == NO_REGION {
        return;
    }
    let r = &w.regions[h.region as usize];
    ui.separator();
    if r.owner == NONE {
        ui.label(format!(
            "{}, unclaimed. About {} foragers.",
            r.name,
            short(r.natives)
        ));
        return;
    }
    ui.strong(format!("{}, {}", r.name, w.nations[r.owner as usize].name));
    ui.label(format!(
        "{} people, {:.0}% literate",
        short(r.people()),
        r.literacy * 100.0
    ));
    ui.label(format!(
        "Unrest {:.0}%, harvest {:.0}% of normal",
        r.unrest * 100.0,
        r.harvest * 100.0
    ));
    if r.plague > 0.05 {
        ui.label(RichText::new("Epidemic").color(theme::WARN));
    }
    if r.occupied > 0.0 {
        ui.label(RichText::new(format!("{:.0}% occupied", r.occupied * 100.0)).color(theme::WARN));
    }
    let top = r
        .pop
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.n.total_cmp(&b.1.n))
        .map_or(0, |x| x.0);
    ui.label(format!(
        "Mostly {}, living at {:.1}x subsistence",
        CLASSES[top].to_lowercase(),
        r.pop[top].living
    ));
    let faith = (0..r.religion.len())
        .max_by(|&a, &b| r.religion[a].total_cmp(&r.religion[b]))
        .unwrap_or(0);
    ui.label(format!("Main faith: {}", w.religions[faith]));
    for v in &w.turmoil.revolts {
        if v.regions.contains(&r.id) {
            ui.label(RichText::new(format!("In a {}", v.kind.name())).color(theme::WARN));
        }
    }
}

fn legend(app: &mut App, ui: &mut egui::Ui) {
    for l in Layer::ALL {
        ui.selectable_value(&mut app.map.layer, l, l.name());
    }
    ui.separator();
    ui.checkbox(&mut app.map.trade, "Trade routes");
    ui.checkbox(&mut app.map.fog, "Fog of war")
        .on_hover_text("Hide what the selected nation has not explored");
    if let Some((lo, hi)) = app.map.layer.range() {
        ui.separator();
        let (r, _) = ui.allocate_exact_size(egui::vec2(120.0, 10.0), egui::Sense::hover());
        for k in 0..24 {
            let c = theme::scale(k as f32 / 23.0);
            let x = r.left() + r.width() * k as f32 / 24.0;
            let cell = egui::Rect::from_min_size(
                egui::pos2(x, r.top()),
                egui::vec2(r.width() / 24.0 + 0.5, r.height()),
            );
            ui.painter().rect_filled(
                cell,
                0.0,
                egui::Color32::from_rgb(
                    (c.r * 255.0) as u8,
                    (c.g * 255.0) as u8,
                    (c.b * 255.0) as u8,
                ),
            );
        }
        ui.horizontal(|ui| {
            ui.small(lo);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.small(hi)
            });
        });
    }
    if app.map.layer == Layer::Resources {
        ui.separator();
        for (name, c) in [
            ("Metal ore", 0xe76624u32),
            ("Coal", 0x9887ef),
            ("Oil", 0xe24d8b),
            ("Precious metal", 0xd28e05),
        ] {
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(egui::vec2(10.0, 10.0), egui::Sense::hover());
                ui.painter().rect_filled(
                    r,
                    2.0,
                    egui::Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8),
                );
                ui.small(name);
            });
        }
    }
}

fn setup_window(app: &mut App, ctx: &egui::Context) {
    let Some(mut cfg) = app.setup else { return };
    let (mut open, mut go) = (true, false);
    egui::Window::new("New world")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("Seed");
                ui.add(egui::DragValue::new(&mut cfg.seed));
                if ui.button("Random").clicked() {
                    cfg.seed = (macroquad::miniquad::date::now() * 1000.0) as u64 % 1_000_000;
                }
            });
            ui.label("Start");
            for s in Start::ALL {
                let on = cfg.history.is_none() && cfg.start == s;
                if ui.radio(on, s.name()).clicked() {
                    if cfg.history.is_some() {
                        cfg = Config {
                            seed: cfg.seed,
                            ai: cfg.ai,
                            ..Config::default()
                        };
                    }
                    cfg.start = s;
                }
            }
            ui.label("Real history");
            for h in History::EVERY {
                if ui.radio(cfg.history == Some(h), h.name()).clicked() {
                    cfg = Config {
                        seed: cfg.seed,
                        ai: cfg.ai,
                        ..Config::replay(h)
                    };
                }
            }
            if cfg.history.is_none() {
                ui.add(egui::Slider::new(&mut cfg.nations, 2..=20).text("nations"));
                ui.horizontal(|ui| {
                    ui.label("Map");
                    for (name, w, h) in [("Small", 64, 32), ("Medium", 100, 50), ("Large", 140, 70)]
                    {
                        if ui.selectable_label(cfg.width == w, name).clicked() {
                            (cfg.width, cfg.height) = (w, h);
                        }
                    }
                });
            }
            ui.label("AI scenario (can be changed at any time)");
            for (name, p) in AiParams::PRESETS {
                ui.radio_value(&mut cfg.ai, p, name);
            }
            go = ui.button("Create world").clicked();
        });
    app.setup = open.then_some(cfg);
    if go {
        app.setup = None;
        app.pending = Some(cfg);
        app.pending_shown = false;
    }
}

/// Draws all panels and returns the part of the window left for the map, plus whether the
/// pointer belongs to the interface.
fn interface(app: &mut App, hover: Option<usize>) -> (Rect, bool) {
    let mut free = Rect::new(0.0, 0.0, screen_width(), screen_height());
    let mut busy = false;
    egui_macroquad::ui(|ctx| {
        if !ctx.wants_keyboard_input() && ctx.input(|i| i.key_pressed(Key::Space)) {
            app.playing = !app.playing;
        }
        egui::TopBottomPanel::top("top").show(ctx, |ui| {
            ui.add_space(3.0);
            top_bar(app, ui);
        });
        egui::SidePanel::right("side")
            .default_width(400.0)
            .width_range(330.0..=700.0)
            .show(ctx, |ui| {
                ui.add_space(4.0);
                panels::nation_picker(app, ui);
                let america = app.has_states();
                ui.horizontal_wrapped(|ui| {
                    for t in Tab::ALL {
                        if t == Tab::America && !america {
                            continue;
                        }
                        ui.selectable_value(&mut app.tab, t, t.name());
                    }
                });
                ui.separator();
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| match app.tab {
                        Tab::Overview => panels::overview(app, ui),
                        Tab::Policy => panels::policy(app, ui),
                        Tab::Ai => panels::ai(app, ui),
                        Tab::Tech => panels::technology(app, ui),
                        Tab::Events => panels::events(app, ui),
                        Tab::Compare => panels::compare(app, ui),
                        Tab::America => america::show(app, ui),
                        Tab::History => panels::history(app, ui),
                        Tab::Turmoil => turmoil::show(app, ui),
                        Tab::Stories => turmoil::stories(app, ui),
                        Tab::Builder => builder::build(app, ui),
                    });
            });
        egui::TopBottomPanel::bottom("charts")
            .resizable(true)
            .default_height(230.0)
            .height_range(120.0..=500.0)
            .show(ctx, |ui| {
                // Without this the panel shrinks to fit its content a little more every frame.
                ui.set_min_height(ui.available_height());
                ui.horizontal(|ui| {
                    ui.label(format!("Charts for {}", app.who()));
                    for (name, span) in [
                        ("All years", None),
                        ("200 years", Some(200.0)),
                        ("50 years", Some(50.0)),
                    ] {
                        ui.selectable_value(&mut app.span, span, name);
                    }
                });
                let size = egui::vec2((ui.available_width() - 24.0) / 3.0, ui.available_height());
                ui.horizontal(|ui| {
                    for i in 0..3 {
                        panels::chart(app, ui, i, size);
                    }
                });
            });
        let r = ctx.available_rect();
        let k = ctx.pixels_per_point() / screen_dpi_scale();
        free = Rect::new(r.left() * k, r.top() * k, r.width() * k, r.height() * k);
        let painter = ctx
            .layer_painter(egui::LayerId::background())
            .with_clip_rect(r);
        app.map.labels(&app.time.world, &painter, k);
        let frame = egui::Frame::popup(&ctx.style());
        egui::Area::new("layers".into())
            .fixed_pos(r.left_top() + egui::vec2(8.0, 8.0))
            .show(ctx, |ui| {
                frame.show(ui, |ui| {
                    ui.set_max_width(130.0);
                    legend(app, ui);
                });
            });
        if let (Some(x), Some(p)) = (hover, ctx.pointer_latest_pos()) {
            if !ctx.is_pointer_over_area() {
                let near_edge = p.x + 270.0 > r.right();
                let at = p + egui::vec2(if near_edge { -260.0 } else { 18.0 }, 12.0);
                egui::Area::new("card".into())
                    .fixed_pos(at)
                    .interactable(false)
                    .constrain_to(r)
                    .show(ctx, |ui| {
                        frame.show(ui, |ui| {
                            ui.set_max_width(230.0);
                            hover_card(app, ui, x);
                        });
                    });
            }
        }
        if let Some((text, until)) = &app.notice {
            if get_time() < *until {
                egui::Area::new("notice".into())
                    .fixed_pos(r.center_top() + egui::vec2(-160.0, 12.0))
                    .show(ctx, |ui| {
                        frame.show(ui, |ui| ui.label(text));
                    });
            }
        }
        setup_window(app, ctx);
        if app.pending.is_some() {
            egui::Area::new("wait".into())
                .fixed_pos(r.center() - egui::vec2(100.0, 20.0))
                .show(ctx, |ui| {
                    frame.show(ui, |ui| ui.heading("Building the world..."));
                });
        }
        busy = ctx.is_pointer_over_area() || ctx.is_using_pointer() || app.setup.is_some();
    });
    (free, busy)
}

fn window() -> Conf {
    Conf {
        window_title: "Economy Simulator".into(),
        window_width: 1440,
        window_height: 900,
        high_dpi: true,
        sample_count: 4,
        ..Default::default()
    }
}

struct Args {
    cfg: Config,
    run_to: Option<f64>,
    layer: Option<Layer>,
    tab: Option<Tab>,
    nation: Option<usize>,
    demo: bool,
    build: bool,
    screenshot: Option<String>,
    story: Option<&'static Scenario>,
}

fn args() -> Args {
    let mut a = Args {
        cfg: Config::default(),
        run_to: None,
        layer: None,
        tab: None,
        nation: None,
        demo: false,
        build: false,
        screenshot: None,
        story: None,
    };
    let mut it = std::env::args().skip(1);
    while let Some(k) = it.next() {
        if k == "--demo" {
            a.demo = true;
            continue;
        }
        if k == "--build" {
            a.build = true;
            continue;
        }
        let v = it.next().unwrap_or_default();
        let named = |n: &str| n.to_lowercase().starts_with(&v.to_lowercase());
        match k.as_str() {
            "--seed" => a.cfg.seed = v.parse().unwrap_or(1),
            "--start" => {
                a.cfg.start = match v.as_str() {
                    "industrial" => Start::Industrial,
                    "modern" => Start::Modern,
                    "ai" => Start::AiEra,
                    _ => Start::StoneAge,
                }
            }
            "--history" => match History::from_key(&v) {
                Some(h) => a.cfg = Config::replay(h),
                None => eprintln!("unknown period {v}"),
            },
            "--preset" => {
                let i: usize = v.parse().unwrap_or(1);
                a.cfg.ai = AiParams::PRESETS[i.min(AiParams::PRESETS.len() - 1)].1;
            }
            "--story" => {
                a.story = SCENARIOS
                    .iter()
                    .find(|s| s.name.to_lowercase() == v.to_lowercase());
            }
            "--run-to" => a.run_to = v.parse().ok(),
            "--layer" => a.layer = Layer::ALL.into_iter().find(|l| named(l.name())),
            "--tab" => a.tab = Tab::ALL.into_iter().find(|t| named(t.name())),
            "--nation" => a.nation = v.parse().ok(),
            "--screenshot" => a.screenshot = Some(v),
            _ => eprintln!("unknown option {k}"),
        }
    }
    a
}

/// Runs the same future three times with different policies, to show how branches work.
fn demo(app: &mut App, year: f64) {
    let run = |app: &mut App| {
        while app.time.world.year < year {
            app.time.advance();
        }
    };
    run(app);
    for (name, rules) in [
        ("Basic income", vec![(P::Ubi, 0.3)]),
        (
            "AI capped",
            vec![(P::AiOfficeCap, 0.2), (P::AiPhysicalCap, 0.1)],
        ),
    ] {
        app.time.switch(0);
        app.time.seek(12);
        app.time.fork(name.into());
        for (policy, v) in rules {
            for nation in 0..app.time.world.nations.len() as u8 {
                app.time.decide(Choice::Policy {
                    nation,
                    policy,
                    value: Some(v),
                });
            }
        }
        run(app);
    }
}

#[macroquad::main(window)]
async fn main() {
    let a = args();
    let cfg = a.story.map_or(a.cfg, |s| s.base.config(a.cfg.seed));
    let mut app = App::new(cfg);
    if let Some(x) = a.story {
        app.tell(x);
    }
    if a.demo {
        let end = a.run_to.unwrap_or(app.time.world.year + 30.0);
        demo(&mut app, end);
    } else if let Some(y) = a.run_to {
        while app.time.world.year < y {
            app.time.advance();
        }
    }
    app.map.layer = a.layer.unwrap_or(app.map.layer);
    app.tab = a.tab.unwrap_or(app.tab);
    if let Some(n) = a.nation {
        app.nation = (n < app.time.world.nations.len()).then_some(n);
    }
    if a.demo {
        app.nation = None;
    }
    if a.build {
        app.builder.start();
    }

    egui_macroquad::cfg(|ctx| {
        ctx.set_theme(egui::Theme::Dark);
        let mut v = egui::Visuals::dark();
        v.panel_fill = theme::PANEL;
        ctx.set_visuals(v);
    });
    let mut area = Rect::new(0.0, 0.0, screen_width(), screen_height());
    let mut busy = false;
    let mut pressed = Vec2::ZERO;
    let mut frames = 0;
    loop {
        clear_background(theme::rgb(0x0b1218));
        if app.pending_shown {
            if let Some(cfg) = app.pending.take() {
                let (story, tab, nation) = (app.story.take(), app.tab, app.nation);
                // Stories from the same world pile up as branches to compare.
                if story.is_none() || cfg != app.time.config {
                    let builder = std::mem::take(&mut app.builder);
                    app = App::new(cfg);
                    app.builder = builder;
                }
                if let Some(x) = story {
                    app.tab = tab;
                    if nation.is_none_or(|n| n < app.time.world.nations.len()) {
                        app.nation = nation;
                    }
                    app.tell(x);
                }
            }
        }
        app.pending_shown = app.pending.is_some();
        app.tick();

        let hover = if busy {
            None
        } else {
            app.map.input(&app.time.world, area)
        };
        let mouse = Vec2::from(mouse_position());
        if is_mouse_button_pressed(MouseButton::Left) {
            pressed = mouse;
        }
        // A click without a drag selects the nation under the pointer.
        if is_mouse_button_released(MouseButton::Left) && pressed.distance(mouse) < 4.0 {
            if let Some(x) = hover {
                let o = app.time.world.hexes[x].owner;
                app.nation = (o != NONE).then_some(o as usize);
            }
        }
        let viewer = app.nation.unwrap_or(usize::MAX);
        let key = (app.time.step, app.time.active);
        if app.map.zoom == 0.0 {
            app.map.input(&app.time.world, area);
        }
        app.map.draw(&app.time.world, key, viewer, area, hover);
        (area, busy) = interface(&mut app, hover);
        egui_macroquad::draw();

        frames += 1;
        // The free area is only known once the panels have been laid out.
        if frames == 3 {
            app.map.zoom = 0.0;
        }
        if let Some(path) = &a.screenshot {
            if frames > 12 && !app.builder.running() {
                get_screen_data().export_png(path);
                return;
            }
        }
        next_frame().await;
    }
}
