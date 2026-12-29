//! Congress, states, people, health care and trading partners of the United States.

use crate::panels::{dim, year_text};
use crate::App;
use econ_sim::america::partners::PARTNERS;
use econ_sim::america::people::GROUPS;
use econ_sim::local::{Local, PLACES};
use econ_sim::policy::POLICIES;
use egui_macroquad::egui::{Grid, Ui};

fn pct(x: f64) -> String {
    // Adding zero turns -0.0 into 0.0.
    format!("{:.1}%", (x * 1000.0).round() / 10.0 + 0.0)
}

fn table<const N: usize>(
    ui: &mut Ui,
    id: &str,
    heads: [&str; N],
    rows: impl IntoIterator<Item = [String; N]>,
) {
    Grid::new(id)
        .num_columns(N)
        .striped(true)
        .spacing([12.0, 3.0])
        .show(ui, |ui| {
            for h in heads {
                ui.label(dim(h));
            }
            ui.end_row();
            for row in rows {
                for (i, cell) in row.into_iter().enumerate() {
                    if i == 0 {
                        ui.label(cell);
                    } else {
                        ui.monospace(cell);
                    }
                }
                ui.end_row();
            }
        });
}

pub fn show(app: &App, ui: &mut Ui) {
    let local = app
        .nation
        .and_then(|i| app.time.world.nations[i].local.as_deref());
    let Some(l) = local else {
        ui.label("Start America today and pick the first nation to see its states and Congress.");
        return;
    };
    congress(l, ui);
    ui.separator();
    states(l, ui);
    ui.separator();
    people(l, ui);
    ui.separator();
    health(l, ui);
    ui.separator();
    trade(l, ui);
}

fn congress(l: &Local, ui: &mut Ui) {
    let p = &l.politics;
    ui.strong("Congress and president");
    ui.label(format!(
        "{} president, approval {}. Next election {}.",
        p.holder(),
        pct(p.approval),
        year_text(p.next)
    ));
    table(
        ui,
        "seats",
        ["", "Democrats", "Republicans"],
        [
            ("House seats", p.house),
            ("Senate seats", p.senate),
            ("Supreme Court, appointed by", p.court),
        ]
        .map(|(name, x)| [name.into(), pct(x), pct(1.0 - x)]),
    );
    ui.label(dim(format!(
        "{} changes became law, {} were struck down by courts.",
        p.passed, p.struck
    )));
    for b in &p.bills {
        ui.label(format!(
            "Waiting since {}: {}",
            year_text(b.since),
            POLICIES[b.policy as usize].name
        ));
    }
    ui.label(dim(
        "Your changes take effect at once unless you turn on \"Congress must pass laws\" in the Policies tab.",
    ));
}

fn states(l: &Local, ui: &mut Ui) {
    ui.strong("State budgets");
    table(
        ui,
        "states",
        ["", "Saved", "Cut", "New taxes", "Debt"],
        PLACES.iter().zip(&l.states.list).map(|(a, s)| {
            [
                a.name.into(),
                pct(s.saved),
                pct(s.cut),
                pct(s.raised),
                pct(s.debt),
            ]
        }),
    );
    ui.label(dim(
        "Saved and cut are shares of state spending. New taxes and debt are shares of local GDP.",
    ));
}

fn people(l: &Local, ui: &mut Ui) {
    let c = &l.cohorts;
    let all = c.all();
    ui.strong("People");
    ui.label(format!(
        "{all:.0} million people. {} are under 20 and {} are 65 or older. {:.2} children per woman.",
        pct(c.young()),
        pct(c.old()),
        c.fertility
    ));
    table(
        ui,
        "groups",
        ["", "Median pay", "Unemployment"],
        GROUPS
            .iter()
            .zip(c.pay.iter().zip(&c.jobless))
            .map(|(g, (&pay, &idle))| [g.name.into(), pct(pay), pct(idle)]),
    );
    ui.label(dim(
        "Pay of women is next to men, pay of the other groups next to white workers.",
    ));
}

fn health(l: &Local, ui: &mut Ui) {
    let h = &l.health;
    ui.strong("Health care");
    ui.label(format!(
        "Care costs {} of GDP. Hospitals keep {} of their income, and {} of those open in 2025 still are.",
        pct(h.spending),
        pct(h.margin),
        pct(h.hospitals)
    ));
    table(
        ui,
        "cover",
        ["Insurance", "People"],
        [
            ("Through a job", h.cover.job),
            ("Bought alone", h.cover.own),
            ("Medicaid", h.cover.medicaid),
            ("Medicare", h.cover.medicare),
            ("Military and other", h.cover.other),
            ("None", h.cover.none),
        ]
        .map(|(name, x)| [name.into(), pct(x)]),
    );
}

fn trade(l: &Local, ui: &mut Ui) {
    let q = &l.partners;
    ui.strong("Trading partners");
    table(
        ui,
        "partners",
        ["", "Imports", "US tariff", "Their answer", "Exports lost"],
        PARTNERS.iter().enumerate().map(|(i, p)| {
            [
                p.name.into(),
                pct(q.imports[i]),
                pct(q.tariff[i]),
                pct(q.answer[i]),
                pct(1.0 - q.exports[i]),
            ]
        }),
    );
    ui.label(dim(
        "Imports are shares of all imports. The answer is the new tariff on American goods.",
    ));
}
