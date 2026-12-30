//! A story put together by hand, played in many worlds next to the same worlds without it.

use crate::panels::{dim, show};
use crate::theme::{series, TEXT_DIM, WARN};
use crate::App;
use econ_sim::policy::{ALL as LAWS, LOCAL_GROUPS, P, POLICIES};
use econ_sim::scenarios::{as_ratio, try_out, Base, Move, Outcome};
use econ_sim::stats::{Fmt, S};
use econ_sim::turmoil::Happening;
use econ_sim::AiParams;
use egui_macroquad::egui::{self, RichText, Ui};
use egui_plot::{Line, Plot, PlotPoints, Polygon};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;

/// What a story is judged by.
const JUDGED: [S; 12] = [
    S::GdpPerHead,
    S::RealWage,
    S::LaborerWage,
    S::OfficeWage,
    S::LivingBottom,
    S::Unemployment,
    S::LaborShare,
    S::Gini,
    S::Unrest,
    S::DebtRatio,
    S::Population,
    S::Literacy,
];

struct Job {
    thread: Option<JoinHandle<Outcome>>,
    done: Arc<AtomicUsize>,
    stop: Arc<AtomicBool>,
    worlds: u32,
}

impl Drop for Job {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

pub struct Builder {
    base: Base,
    moves: Vec<(f64, Move)>,
    worlds: u32,
    find: String,
    shown: usize,
    job: Option<Job>,
    result: Option<Outcome>,
    failed: bool,
}

impl Default for Builder {
    fn default() -> Self {
        Self {
            base: Base::Ai,
            moves: vec![
                (0.0, Move::Ai(AiParams::PRESETS[2].1)),
                (5.0, Move::All(P::Ubi, 0.1)),
            ],
            worlds: 12,
            find: String::new(),
            shown: 0,
            job: None,
            result: None,
            failed: false,
        }
    }
}

impl Builder {
    pub fn running(&self) -> bool {
        self.job.is_some()
    }

    pub fn start(&mut self) {
        let (base, moves, worlds) = (self.base, self.moves.clone(), self.worlds);
        let done = Arc::new(AtomicUsize::new(0));
        let stop = Arc::new(AtomicBool::new(false));
        let (d, s) = (done.clone(), stop.clone());
        let thread = std::thread::spawn(move || try_out(base, &moves, &JUDGED, worlds, &d, &s));
        self.failed = false;
        self.job = Some(Job {
            thread: Some(thread),
            done,
            stop,
            worlds,
        });
    }

    /// Takes the result of a job that is finished.
    fn collect(&mut self) {
        let ready =
            (self.job.as_ref()).is_some_and(|j| j.thread.as_ref().is_some_and(|t| t.is_finished()));
        if ready {
            let thread = self.job.take().and_then(|mut j| j.thread.take());
            match thread.map(JoinHandle::join) {
                Some(Ok(r)) if r.worlds > 0 => self.result = Some(r),
                _ => self.failed = true,
            }
        }
    }
}

pub fn build(app: &mut App, ui: &mut Ui) {
    let b = &mut app.builder;
    b.collect();
    ui.label(dim(
        "Put events and laws together, and see what they change on average. Each world runs twice with the same chance events, once with your story and once without.",
    ));
    ui.add_enabled_ui(!b.running(), |ui| edit(b, ui));
    ui.separator();
    if let Some(j) = &b.job {
        let done = j.done.load(Ordering::Relaxed);
        ui.add(
            egui::ProgressBar::new(done as f32 / j.worlds as f32)
                .text(format!("{done} of {} worlds", j.worlds)),
        );
        if ui.button("Stop").clicked() {
            b.job = None;
        }
        ui.ctx().request_repaint();
    } else if ui.button("Run").clicked() {
        b.start();
    }
    if b.failed {
        ui.label(RichText::new("The run ended without a result.").color(WARN));
    }
    if let Some(r) = &b.result {
        outcome(r, &mut b.shown, ui);
    }
}

fn edit(b: &mut Builder, ui: &mut Ui) {
    let before = b.base;
    ui.horizontal(|ui| {
        egui::ComboBox::from_id_salt("base")
            .selected_text(b.base.name())
            .show_ui(ui, |ui| {
                for x in Base::ALL {
                    ui.selectable_value(&mut b.base, x, x.name());
                }
            });
        ui.add(egui::Slider::new(&mut b.worlds, 4..=48).text("worlds"));
    });
    if before != b.base {
        b.result = None;
    }
    let last = b.base.horizons()[1];
    ui.strong("What happens");
    let mut gone = None;
    for (i, (after, m)) in b.moves.iter_mut().enumerate() {
        ui.push_id(i, |ui| {
            ui.horizontal(|ui| {
                if ui.small_button("x").on_hover_text("Remove").clicked() {
                    gone = Some(i);
                }
                ui.add(
                    egui::DragValue::new(after)
                        .range(0.0..=last)
                        .speed(0.2)
                        .max_decimals(0)
                        .prefix("year "),
                );
                one(m, b.base, ui);
            });
        });
    }
    if let Some(i) = gone {
        b.moves.remove(i);
    }
    if b.moves.is_empty() {
        ui.label("Nothing yet. Add something below.");
    }
    ui.horizontal(|ui| {
        egui::ComboBox::from_id_salt("event")
            .selected_text("Add an event")
            .show_ui(ui, |ui| {
                for (what, name, note) in Happening::ALL {
                    let fits = b.base != Base::America || !what.needs_rivals();
                    if fits
                        && ui
                            .selectable_label(false, name)
                            .on_hover_text(note)
                            .clicked()
                    {
                        b.moves.push((0.0, Move::Do(what)));
                    }
                }
            });
        egui::ComboBox::from_id_salt("machines")
            .selected_text("Add an AI path")
            .show_ui(ui, |ui| {
                for (name, p) in AiParams::PRESETS {
                    if ui.selectable_label(false, name).clicked() {
                        b.moves.push((0.0, Move::Ai(p)));
                    }
                }
            });
    });
    ui.horizontal(|ui| {
        ui.label("Add a law");
        ui.add(egui::TextEdit::singleline(&mut b.find).hint_text("type to search"));
    });
    let words = b.find.trim().to_lowercase();
    if !words.is_empty() {
        let found = LAWS.iter().filter(|p| {
            let d = &POLICIES[**p as usize];
            let local = LOCAL_GROUPS.contains(&d.group);
            (b.base == Base::America || !local) && d.name.to_lowercase().contains(&words)
        });
        let mut picked = None;
        for p in found.take(8) {
            let d = &POLICIES[*p as usize];
            if ui.button(d.name).on_hover_text(d.note).clicked() {
                picked = Some(*p);
            }
        }
        if let Some(p) = picked {
            let d = &POLICIES[p as usize];
            b.moves.push((0.0, Move::Set(p, 0.5 * (d.min + d.max))));
            b.find.clear();
        }
    }
}

/// One line of the story: its name, who it happens to and how strong it is.
fn one(m: &mut Move, base: Base, ui: &mut Ui) {
    let many = base != Base::America;
    let everyone = |ui: &mut Ui, all: &mut bool| {
        many && ui
            .checkbox(all, "everywhere")
            .on_hover_text("In every nation, not only the first")
            .changed()
    };
    match m {
        Move::Set(p, v) | Move::All(p, v) => {
            let (p, d) = (*p, &POLICIES[*p as usize]);
            let k = if d.unit.starts_with('%') { 100.0 } else { 1.0 };
            let mut x = *v * k;
            ui.label(d.name).on_hover_text(d.note);
            let drag = egui::DragValue::new(&mut x)
                .range(d.min * k..=d.max * k)
                .speed((d.max - d.min) * k / 200.0)
                .max_decimals(1)
                .suffix(format!(" {}", d.unit));
            ui.add(drag);
            let v = x / k;
            let mut all = matches!(m, Move::All(..));
            everyone(ui, &mut all);
            *m = if all && many {
                Move::All(p, v)
            } else {
                Move::Set(p, v)
            };
        }
        Move::Do(what) | Move::Every(what) => {
            let what = *what;
            let known = Happening::ALL.iter().find(|x| x.0 == what);
            if let Some((_, name, note)) = known {
                ui.label(*name).on_hover_text(*note);
            }
            let mut all = matches!(m, Move::Every(..));
            if everyone(ui, &mut all) {
                *m = if all {
                    Move::Every(what)
                } else {
                    Move::Do(what)
                };
            }
        }
        Move::Ai(p) => {
            let known = AiParams::PRESETS.iter().find(|x| x.1 == *p);
            ui.label(format!("AI: {}", known.map_or("custom", |x| x.0)));
        }
        Move::Shock(..) | Move::Future(..) | Move::Chaos(..) => {}
    }
}

fn change(x: f64, s: S) -> String {
    if as_ratio(s) {
        format!("{:+.1}%", 100.0 * x)
    } else {
        format!("{:+.1}", 100.0 * x)
    }
}

fn outcome(r: &Outcome, shown: &mut usize, ui: &mut Ui) {
    ui.strong(format!(
        "Change against the usual course, {} worlds",
        r.worlds
    ));
    ui.label(dim(
        "Middle of all worlds, and the range that holds 80% of them. Values without % are points. Click a row for its chart.",
    ));
    let last = r.years.len() - 1;
    egui::Grid::new("outcome")
        .num_columns(4)
        .striped(true)
        .spacing([12.0, 3.0])
        .show(ui, |ui| {
            let head = [
                String::new(),
                format!("{:.0} years", r.years[last / 3]),
                format!("{:.0} years", r.years[last]),
                "Range".into(),
            ];
            for h in head {
                ui.label(dim(h));
            }
            ui.end_row();
            for (k, s) in JUDGED.iter().enumerate() {
                let layout = egui::Layout::left_to_right(egui::Align::Center);
                ui.allocate_ui_with_layout(egui::vec2(150.0, 18.0), layout, |ui| {
                    ui.set_min_width(150.0);
                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
                    ui.selectable_value(shown, k, s.name());
                });
                let c = &r.changes[k];
                ui.monospace(change(c[last / 3][1], *s));
                ui.monospace(change(c[last][1], *s));
                let [low, _, high] = c[last].map(|x| 100.0 * x);
                ui.monospace(format!("{low:+.0} to {high:+.0}"));
                ui.end_row();
            }
        });
    let c = &r.changes[*shown];
    let line = |q: usize| -> Vec<[f64; 2]> {
        let points = r.years.iter().zip(c);
        std::iter::once([0.0, 0.0])
            .chain(points.map(|(y, v)| [*y, v[q]]))
            .collect()
    };
    ui.add_space(4.0);
    ui.label(format!(
        "{}, change by years after the start",
        JUDGED[*shown].name()
    ));
    Plot::new("outcome_chart")
        .height(200.0)
        .width(ui.available_width())
        .allow_drag(false)
        .allow_zoom(false)
        .allow_scroll(false)
        .allow_boxed_zoom(false)
        .y_axis_min_width(42.0)
        .y_axis_formatter(|m, _| format!("{:.0}%", 100.0 * m.value))
        .label_formatter(|_, p| format!("year {:.0}\n{}", p.x, show(p.y, Fmt::Percent)))
        .show(ui, |p| {
            // One strip per year, because a shape that bends inwards cannot be filled whole.
            let (low, high) = (line(0), line(2));
            for (a, b) in low.windows(2).zip(high.windows(2)) {
                p.polygon(
                    Polygon::new(PlotPoints::from(vec![a[0], a[1], b[1], b[0]]))
                        .fill_color(series(0).gamma_multiply(0.2))
                        .stroke(egui::Stroke::NONE),
                );
            }
            p.hline(egui_plot::HLine::new(0.0).color(TEXT_DIM).width(1.0_f32));
            p.line(
                Line::new(PlotPoints::from(line(1)))
                    .color(series(0))
                    .width(2.0_f32),
            );
        });
}
