//! Runs random worlds from the stone age and writes what happened: `worlds OUT_DIR [worlds] [end]`.
//!
//! Every world runs three times with the same seed: as it is, with closed borders (nobody trades)
//! and without wars. `nations.csv` holds a sample of every nation, `pairs.csv` of every two
//! nations that know each other, `wars.csv` every war, and `techs.csv` who found what and when.

use econ_sim::policy::P;
use econ_sim::stats::{world, S};
use econ_sim::tech::{has, ALL, T, TECHS};
use econ_sim::types::{trade_ix, War, WarCause, MAXN, NG};
use econ_sim::{Config, World};
use std::fmt::Write as _;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

const VARIANTS: [&str; 3] = ["normal", "closed", "peace"];

const SAMPLED: [S; 20] = [
    S::Population,
    S::GdpPerHead,
    S::Gini,
    S::Unrest,
    S::TradeShare,
    S::Techs,
    S::Literacy,
    S::LifeExpectancy,
    S::FarmShare,
    S::IndustryShare,
    S::Unemployment,
    S::Inflation,
    S::DebtRatio,
    S::TaxShare,
    S::Regions,
    S::LaborShare,
    S::Food,
    S::Soldiers,
    S::AiOffice,
    S::Warming,
];

#[derive(Default)]
struct Out {
    nations: String,
    worlds: String,
    pairs: String,
    wars: String,
    techs: String,
}

/// A world stops this long after its first steam engine. The real one is at about 255.
const AFTER_STEAM: f64 = 330.0;

/// Years between samples. The modern age moves faster.
fn gap(year: f64) -> f64 {
    if year < 1500.0 {
        20.0
    } else {
        5.0
    }
}

/// Trade between two nations as a share of the smaller economy.
fn bond(w: &World, i: usize, j: usize) -> f64 {
    let (a, b) = (&w.nations[i], &w.nations[j]);
    let flow: f64 = (0..NG)
        .map(|g| w.trade[trade_ix(i, j, g)] * a.price[g] + w.trade[trade_ix(j, i, g)] * b.price[g])
        .sum();
    flow / (a.flows.gdp.min(b.flows.gdp) + 1e-9)
}

fn borders(w: &World) -> Vec<bool> {
    let mut v = vec![false; MAXN * MAXN];
    for r in w.regions.iter().filter(|r| (r.owner as usize) < MAXN) {
        for &q in &r.neighbors {
            let o = w.regions[q as usize].owner;
            if (o as usize) < MAXN && o != r.owner {
                v[r.owner as usize * MAXN + o as usize] = true;
            }
        }
    }
    v
}

/// What two nations looked like at a sample, kept until it is known whether they went to war.
struct Pair {
    ends: (usize, usize),
    text: String,
    fought: bool,
}

fn run(seed: u64, variant: &str, end: f64) -> Out {
    let mut w = World::new(&Config {
        seed,
        ..Config::default()
    });
    let mut out = Out::default();
    let tag = format!("{seed},{variant}");
    let mut next = w.year;
    let mut pairs: Vec<Pair> = Vec::new();
    let mut known: Vec<Option<u64>> = w.nations.iter().map(|n| Some(n.tech)).collect();
    let mut wars: Vec<(War, String)> = Vec::new();
    let mut stop = end;
    while w.year < stop {
        for n in &mut w.nations {
            match variant {
                "closed" => n.overrides[P::Openness as usize] = Some(0.0),
                "peace" => n.relations.iter_mut().for_each(|r| *r = r.max(0.0)),
                _ => {}
            }
        }
        if w.year >= next {
            next = w.year + gap(w.year);
            for p in pairs.drain(..) {
                let _ = writeln!(out.pairs, "{},{}", p.text, p.fought as u8);
            }
            sample(&w, &tag, &mut out, &mut pairs);
        }
        w.step();
        if stop == end && w.nations.iter().any(|n| n.alive && has(n.tech, T::Steam)) {
            stop = end.min(w.year + AFTER_STEAM);
        }
        let peace: Vec<_> = w
            .events
            .drain(..)
            .filter(|e| e.text.starts_with("made peace with"))
            .collect();
        let mut kept = Vec::new();
        for (old, start) in wars.drain(..) {
            let same = |x: &&War| {
                (x.attacker, x.defender, x.start) == (old.attacker, old.defender, old.start)
            };
            if let Some(now) = w.wars.iter().find(same) {
                kept.push((now.clone(), start));
                continue;
            }
            let end = peace.iter().find(|e| {
                let with = format!("made peace with {} ", w.nations[old.defender as usize].name);
                e.nation == old.attacker && e.text.starts_with(&with)
            });
            let taken: Vec<&str> = end
                .and_then(|e| e.text.split_once("Regions taken: "))
                .map(|(_, x)| {
                    x.split(|c: char| !c.is_ascii_digit())
                        .filter(|x| !x.is_empty())
                        .collect()
                })
                .unwrap_or_default();
            let _ = writeln!(
                out.wars,
                "{tag},{start},{:.2},{:.0},{},{}",
                w.year - old.start,
                old.deaths,
                taken.first().unwrap_or(&""),
                taken.get(1).unwrap_or(&"")
            );
        }
        wars = kept;
        for x in &w.wars {
            let (i, j) = (x.attacker as usize, x.defender as usize);
            if wars.iter().any(|(y, _)| {
                (y.attacker, y.defender, y.start) == (x.attacker, x.defender, x.start)
            }) {
                continue;
            }
            let (a, b) = (&w.nations[i], &w.nations[j]);
            let cause = match x.cause {
                WarCause::Resources => "resources",
                WarCause::Territory => "territory",
                WarCause::Rivalry => "rivalry",
            };
            let start = format!(
                "{:.2},{i},{j},{cause},{:.3},{},{},{},{}",
                x.start,
                a.strength() / b.strength().max(1.0),
                a.tech.count_ones(),
                b.tech.count_ones(),
                a.gov.name(),
                b.gov.name()
            );
            wars.push((x.clone(), start));
            for p in &mut pairs {
                p.fought |= p.ends == (i.max(j), i.min(j));
            }
        }
        known.resize(w.nations.len(), None);
        for (n, old) in w.nations.iter().zip(&mut known) {
            // A new nation starts with what its parent knew, which is not a discovery.
            let fresh = n.alive.then_some(n.tech);
            if let (Some(a), Some(b)) = (*old, fresh) {
                for &t in ALL.iter().filter(|&&t| has(b, t) && !has(a, t)) {
                    let _ = writeln!(
                        out.techs,
                        "{tag},{:.2},{},{}",
                        w.year, n.id, TECHS[t as usize].name
                    );
                }
            }
            *old = fresh;
        }
    }
    out
}

fn sample(w: &World, tag: &str, out: &mut Out, pairs: &mut Vec<Pair>) {
    let all = world(&w.nations);
    let alive = w.nations.iter().filter(|n| n.alive).count();
    let _ = write!(out.worlds, "{tag},{:.2},{alive},{}", w.year, w.wars.len());
    for s in SAMPLED {
        let _ = write!(out.worlds, ",{:.5}", all[s as usize]);
    }
    out.worlds.push('\n');
    for n in w.nations.iter().filter(|n| n.alive) {
        let mine = || w.regions.iter().filter(|r| r.owner == n.id);
        let count = mine().count().max(1) as f64;
        let mean = |f: &dyn Fn(&econ_sim::types::Region) -> f64| mine().map(f).sum::<f64>() / count;
        let fight = w
            .wars
            .iter()
            .any(|x| x.attacker == n.id || x.defender == n.id);
        let _ = write!(
            out.nations,
            "{tag},{:.2},{},{},{:.1},{:.4},{:.4},{:.4},{:.4},{},{}",
            w.year,
            n.id,
            n.gov.name(),
            n.gov_age,
            mean(&|r| r.coastal as u8 as f64),
            mean(&|r| r.land),
            mean(&|r| r.ore + r.coal),
            mean(&|r| r.soil),
            n.contact.iter().filter(|x| **x).count(),
            fight as u8
        );
        for s in SAMPLED {
            let _ = write!(out.nations, ",{:.5}", n.stats[s as usize]);
        }
        out.nations.push('\n');
    }
    if !tag.ends_with("normal") {
        return;
    }
    let border = borders(w);
    for i in 0..w.nations.len() {
        for j in 0..i {
            let (a, b) = (&w.nations[i], &w.nations[j]);
            if !a.alive || !b.alive || !a.contact[j] || w.at_war(i as u8, j as u8) {
                continue;
            }
            let near = border[i * MAXN + j];
            let sail = has(a.tech, T::Navigation) && has(b.tech, T::Navigation);
            if !near && !sail {
                continue;
            }
            let free = [a, b]
                .iter()
                .filter(|n| n.gov.name() == "Democracy")
                .count();
            let text = format!(
                "{},{:.2},{:.2},{i},{j},{:.5},{:.3},{},{free},{},{:.3},{}",
                tag,
                w.year,
                gap(w.year),
                bond(w, i, j),
                a.relations[j],
                near as u8,
                (has(a.tech, T::Nuclear) && has(b.tech, T::Nuclear)) as u8,
                (a.strength().max(1.0) / b.strength().max(1.0)).ln().abs(),
                a.tech.count_ones().min(b.tech.count_ones())
            );
            pairs.push(Pair {
                ends: (i, j),
                text,
                fought: false,
            });
        }
    }
}

fn main() -> std::io::Result<()> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let dir = std::path::PathBuf::from(a.first().map_or("worlds_out", |x| x));
    let count: u64 = a.get(1).and_then(|x| x.parse().ok()).unwrap_or(48);
    let end: f64 = a.get(2).and_then(|x| x.parse().ok()).unwrap_or(2100.0);
    std::fs::create_dir_all(&dir)?;
    let next = AtomicU64::new(0);
    let done: Mutex<Vec<(u64, Out)>> = Mutex::new(Vec::new());
    let threads = std::thread::available_parallelism().map_or(4, |x| x.get());
    std::thread::scope(|sc| {
        for _ in 0..threads {
            sc.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= count * VARIANTS.len() as u64 {
                    break;
                }
                let k = VARIANTS.len() as u64;
                let out = run(1 + i / k, VARIANTS[(i % k) as usize], end);
                done.lock().unwrap().push((i, out));
            });
        }
    });
    let mut runs = done.into_inner().unwrap();
    runs.sort_by_key(|x| x.0);
    let stats: Vec<String> = SAMPLED.iter().map(|s| format!("{s:?}")).collect();
    let stats = stats.join(",");
    let join = |f: fn(&Out) -> &str| runs.iter().map(|(_, o)| f(o)).collect::<String>();
    let files = [
        (
            "nations.csv",
            format!("seed,variant,year,nation,gov,gov_age,coast,land,minerals,soil,contacts,at_war,{stats}"),
            join(|o| &o.nations),
        ),
        (
            "worlds.csv",
            format!("seed,variant,year,nations,wars,{stats}"),
            join(|o| &o.worlds),
        ),
        (
            "pairs.csv",
            "seed,variant,year,years,a,b,trade,relations,border,democracies,both_nuclear,strength_gap,techs,war".into(),
            join(|o| &o.pairs),
        ),
        (
            "wars.csv",
            "seed,variant,start,attacker,defender,cause,strength,attacker_techs,defender_techs,attacker_gov,defender_gov,years,deaths,taken_by_attacker,taken_by_defender".into(),
            join(|o| &o.wars),
        ),
        (
            "techs.csv",
            "seed,variant,year,nation,tech".into(),
            join(|o| &o.techs),
        ),
    ];
    for (name, head, body) in files {
        std::fs::write(dir.join(name), format!("{head}\n{body}"))?;
    }
    Ok(())
}
