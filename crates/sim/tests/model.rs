//! Checks that must hold for any world: the books balance, history is reproducible, and broad
//! economic patterns match the historical record.

use econ_sim::experiments::{apply, MODELS, WHAT_IFS};
use econ_sim::history::History;
use econ_sim::policy::P;
use econ_sim::stats::{world, S};
use econ_sim::timeline::Branch;
use econ_sim::types::GOODS;
use econ_sim::{AiParams, Choice, Config, Shock, ShockKind, Start, Timeline, World};

fn run_to(w: &mut World, year: f64) {
    while w.year < year {
        w.step();
        w.events.clear();
        let e = w.money_error();
        assert!(e < 1e-5, "money does not balance in {}: {e:e}", w.year);
        assert!(w.nations.iter().all(|n| n.pay_trend.is_finite()));
    }
}

fn get(w: &World, s: S) -> f64 {
    world(&w.nations)[s as usize] as f64
}

fn ai_world(preset: usize) -> World {
    World::new(&Config {
        start: Start::AiEra,
        ai: AiParams::PRESETS[preset].1,
        ..Default::default()
    })
}

#[test]
fn ancient_growth_goes_into_people_not_income() {
    let mut w = World::new(&Config::default());
    run_to(&mut w, -3000.0);
    let (people, income) = (get(&w, S::Population), get(&w, S::GdpPerHead));
    run_to(&mut w, 0.0);
    assert!(get(&w, S::Population) > 1.4 * people);
    let growth = get(&w, S::GdpPerHead) / income;
    assert!(
        (0.6..1.7).contains(&growth),
        "income changed {growth}x in 3000 years"
    );
}

#[test]
fn industrial_start_takes_off() {
    // Luck moves a single world a lot, so this looks at the average of a few.
    let gains: Vec<(f64, f64)> = std::thread::scope(|sc| {
        let runs: Vec<_> = (1..=4)
            .map(|seed| {
                sc.spawn(move || {
                    let mut w = World::new(&Config {
                        seed,
                        start: Start::Industrial,
                        ..Default::default()
                    });
                    let (income, farms) = (get(&w, S::GdpPerHead), get(&w, S::FarmShare));
                    run_to(&mut w, 1950.0);
                    (
                        get(&w, S::GdpPerHead) / income,
                        get(&w, S::FarmShare) / farms,
                    )
                })
            })
            .collect();
        runs.into_iter().map(|x| x.join().unwrap()).collect()
    });
    let n = gains.len() as f64;
    let income = gains.iter().map(|x| x.0).sum::<f64>() / n;
    assert!(income > 2.5, "income grew {income}x in a century");
    assert!(gains.iter().map(|x| x.1).sum::<f64>() / n < 0.6);
}

#[test]
fn modern_economy_stays_in_plausible_ranges() {
    let mut w = World::new(&Config {
        start: Start::Modern,
        ..Default::default()
    });
    let income = get(&w, S::GdpPerHead);
    run_to(&mut w, 2010.0);
    let growth = (get(&w, S::GdpPerHead) / income).powf(1.0 / 40.0) - 1.0;
    assert!((0.005..0.05).contains(&growth), "growth {growth}");
    assert!((0.01..0.2).contains(&get(&w, S::Unemployment)));
    assert!((0.25..0.6).contains(&get(&w, S::Gini)));
    assert!((0.55..0.8).contains(&get(&w, S::LaborShare)));
    assert!(get(&w, S::Inflation).abs() < 0.12);
}

/// Averages hide trouble inside single nations, so these look at each one.
#[test]
fn single_nations_do_not_swing_wildly_or_stop_investing() {
    let mut t = Timeline::new(Config {
        start: Start::Modern,
        seed: 2,
        ..Default::default()
    });
    while t.world.year < 2000.0 {
        t.advance();
    }
    let machinery = GOODS.iter().position(|g| *g == "Machinery").unwrap();
    let rows: Vec<_> = t.branch().rows.iter().filter(|r| r.year > 1975.0).collect();
    for (i, n) in t.world.nations.iter().enumerate().filter(|(_, n)| n.alive) {
        assert!(n.fill[machinery] > 0.3, "{} cannot buy machines", n.name);
        let gdp: Vec<f64> = rows
            .iter()
            .filter_map(|r| Timeline::value(r, Some(i), S::GdpPerHead))
            .collect();
        let growth: Vec<f64> = gdp.windows(13).map(|w| (w[12] / w[0]).ln()).collect();
        let mean = growth.iter().sum::<f64>() / growth.len() as f64;
        let spread = growth.iter().map(|g| (g - mean).powi(2)).sum::<f64>() / growth.len() as f64;
        assert!(
            spread.sqrt() < 0.09,
            "{} growth varies by {:.3}",
            n.name,
            spread.sqrt()
        );
    }
}

#[test]
fn losing_land_shrinks_the_economy_with_it() {
    let mut w = World::new(&Config {
        start: Start::Industrial,
        ..Default::default()
    });
    run_to(&mut w, 1852.0);
    let total = |w: &World| w.nations[0].flows.gdp + w.nations[1].flows.gdp;
    let (before, sum) = (w.nations[0].flows.gdp, total(&w));
    let lost: Vec<usize> = (0..w.regions.len())
        .filter(|&r| w.regions[r].owner == 0 && w.nations[0].capital as usize != r)
        .collect();
    for r in lost {
        w.transfer(r, 1);
    }
    assert!(w.nations[0].flows.gdp < 0.7 * before);
    // Both use metal money at par in this era.
    assert!((total(&w) / sum - 1.0).abs() < 1e-6);
    run_to(&mut w, 1880.0);
}

#[test]
fn office_ai_hurts_office_pay_and_labor_share() {
    let (mut none, mut office) = (ai_world(0), ai_world(2));
    run_to(&mut none, 2042.0);
    run_to(&mut office, 2042.0);
    let relative = |w: &World| get(w, S::OfficeWage) / get(w, S::LaborerWage);
    assert!(relative(&office) < 0.8 * relative(&none));
    assert!(get(&office, S::LaborShare) < get(&none, S::LaborShare) - 0.05);
    assert!(get(&office, S::OfficeUnemployment) > get(&none, S::OfficeUnemployment));
}

#[test]
fn basic_income_lowers_inequality() {
    let (mut without, mut with) = (ai_world(3), ai_world(3));
    for i in 0..with.nations.len() as u8 {
        without.set_policy(i, P::Ubi, Some(0.0));
        with.set_policy(i, P::Ubi, Some(0.3));
    }
    run_to(&mut without, 2050.0);
    run_to(&mut with, 2050.0);
    assert!(get(&with, S::Gini) < get(&without, S::Gini) - 0.04);
    assert!(get(&with, S::TaxShare) > get(&without, S::TaxShare));
}

#[test]
fn same_seed_gives_same_history() {
    let run = || {
        let mut w = World::new(&Config {
            start: Start::Modern,
            seed: 7,
            ..Default::default()
        });
        run_to(&mut w, 1980.0);
        world(&w.nations)
    };
    assert_eq!(run(), run());
}

#[test]
fn rewinding_reproduces_history_and_branches_diverge() {
    let mut t = Timeline::new(Config {
        start: Start::AiEra,
        ..Default::default()
    });
    for _ in 0..150 {
        t.advance();
    }
    let end = t.step;
    let first = t.branch().rows.last().unwrap().world.clone();
    t.seek(40);
    t.seek(end);
    assert_eq!(world(&t.world.nations), first, "replay must be exact");

    t.seek(60);
    let forked = t.decide(Choice::Policy {
        nation: 0,
        policy: P::Ubi,
        value: Some(0.4),
    });
    assert!(forked && t.branches.len() == 2);
    for _ in 0..90 {
        t.advance();
    }
    assert_ne!(world(&t.world.nations), first);
    t.switch(0);
    t.seek(end);
    assert_eq!(
        world(&t.world.nations),
        first,
        "the original branch must be untouched"
    );
}

#[test]
fn saves_reload_exactly() {
    let mut t = Timeline::new(Config {
        start: Start::AiEra,
        ..Default::default()
    });
    for _ in 0..30 {
        t.advance();
    }
    t.decide(Choice::Policy {
        nation: 1,
        policy: P::IncomeTax,
        value: Some(0.5),
    });
    for _ in 0..30 {
        t.advance();
    }
    t.seek(20);
    t.decide(Choice::Ai(AiParams::PRESETS[3].1));
    for _ in 0..30 {
        t.advance();
    }
    let path = std::env::temp_dir().join(format!("econsim-test-{}.sav", std::process::id()));
    t.save(&path).unwrap();
    let back = Timeline::load(&path).unwrap();
    std::fs::remove_file(&path).unwrap();
    assert_eq!(back.branches.len(), 2);
    assert_eq!((back.active, back.step), (t.active, t.step));
    assert_eq!(world(&back.world.nations), world(&t.world.nations));
}

fn replay(h: History, seed: u64) -> Timeline {
    let mut t = Timeline::new(Config {
        seed,
        ..Config::replay(h)
    });
    while t.world.year < h.span().1 - 1e-6 {
        t.advance();
        let e = t.world.money_error();
        assert!(
            e < 1e-5,
            "money does not balance in {}: {e:e}",
            t.world.year
        );
    }
    t
}

/// Mean of a statistic for the replayed nation over some years.
fn over(b: &Branch, s: S, from: f64, to: f64) -> f64 {
    let v: Vec<f64> = b
        .rows
        .iter()
        .filter(|r| r.year > from && r.year <= to)
        .filter_map(|r| Timeline::value(r, Some(0), s))
        .collect();
    v.iter().sum::<f64>() / v.len() as f64
}

#[test]
fn replayed_depression_has_a_slump_deflation_and_a_recovery() {
    let t = replay(History::Depression, 1);
    let b = t.branch();
    let (before, slump, later) = (
        over(b, S::GdpPerHead, 1928.0, 1929.0),
        over(b, S::GdpPerHead, 1931.0, 1933.0),
        over(b, S::GdpPerHead, 1939.0, 1940.0),
    );
    assert!(slump < 0.92 * before, "{before} to {slump}");
    assert!(later > 1.1 * slump);
    assert!(over(b, S::Unemployment, 1931.0, 1933.0) > 0.1);
    assert!(over(b, S::PriceLevel, 1932.0, 1933.0) < 0.95 * over(b, S::PriceLevel, 1929.0, 1930.0));
}

#[test]
fn every_replay_runs_and_can_be_scored() {
    for h in [History::Gilded, History::Postwar, History::Recent] {
        let t = replay(h, 2);
        let scores = h.compare(t.branch());
        assert!(scores.len() >= 5, "{}", h.name());
        assert!(scores
            .iter()
            .all(|s| s.error.is_finite() && s.moves.is_finite()));
        assert!(over(t.branch(), S::Unemployment, h.span().0 + 2.0, h.span().1) < 0.2);
    }
}

#[test]
fn shocks_hurt_and_the_books_still_balance() {
    // One world can get lucky, so each shock is judged on several.
    let losses = |seed: u64| -> Vec<f64> {
        let cfg = Config {
            seed,
            start: Start::Modern,
            width: 60,
            height: 36,
            nations: 3,
            max_firms: 1500,
            ..Default::default()
        };
        let mut start = World::new(&cfg);
        run_to(&mut start, 1975.0);
        let total = |mut w: World| {
            let mut sum = 0.0;
            while w.year < 1977.0 {
                let y = w.year + 0.01;
                run_to(&mut w, y);
                sum += get(&w, S::GdpPerHead);
            }
            assert!(w.money_error() < 1e-6);
            sum
        };
        let calm = total(start.clone());
        let hurt = ShockKind::ALL.iter().map(|&(kind, _, size, years)| {
            let mut hit = start.clone();
            for n in &mut hit.nations {
                n.shocks.push(Shock {
                    kind,
                    size: 1.5 * size,
                    years,
                    age: 0.0,
                });
            }
            total(hit) / calm - 1.0
        });
        hurt.collect()
    };
    let runs: Vec<Vec<f64>> = std::thread::scope(|sc| {
        let h: Vec<_> = (1..=6).map(|s| sc.spawn(move || losses(s))).collect();
        h.into_iter().map(|x| x.join().unwrap()).collect()
    });
    for (k, (_, name, ..)) in ShockKind::ALL.iter().enumerate() {
        let each: Vec<f64> = runs.iter().map(|r| r[k]).collect();
        let mean = each.iter().sum::<f64>() / each.len() as f64;
        println!("{name}: {mean:+.4} from {each:.4?}");
        assert!(mean < 0.0, "{name} raised income: {each:?}");
    }
}

#[test]
fn what_ifs_keep_the_past_and_change_the_future() {
    let x = WHAT_IFS
        .iter()
        .find(|x| x.name == "No rescue in 2008")
        .unwrap();
    let mut t = replay(x.period, 1);
    x.run(&mut t, 2012.0);
    let [real, other] = &t.branches[..] else {
        panic!("expected two branches")
    };
    let k = t.branches[1].fork_step as usize;
    let at = |b: &Branch, i: usize| Timeline::value(&b.rows[i], Some(0), S::GdpPerHead);
    assert_eq!(at(real, k), at(other, k));
    assert_ne!(at(real, k + 12), at(other, k + 12));
}

/// Taxes once came in at 1.4 times the planned level, which quietly cancelled every deficit.
#[test]
fn planned_deficits_turn_into_debt() {
    let debt_after = |deficit: f64| {
        let mut t = Timeline::new(Config {
            start: Start::Modern,
            width: 60,
            height: 36,
            nations: 3,
            max_firms: 1500,
            ..Default::default()
        });
        t.decide(Choice::Policy {
            nation: 0,
            policy: P::Deficit,
            value: Some(deficit),
        });
        while t.world.year < 1980.0 {
            t.advance();
        }
        over(t.branch(), S::DebtRatio, 1979.0, 1980.0)
    };
    let (none, some) = (debt_after(0.0), debt_after(0.06));
    assert!(
        some > none + 0.2,
        "debt {none} without and {some} with deficits"
    );
}

/// Banks once had nothing to lend against after a switch, and income fell by up to 99%.
#[test]
fn giving_up_the_central_bank_is_survivable() {
    for model in ["Laissez-faire", "No central bank", "Gold standard"] {
        let mut t = Timeline::new(Config {
            start: Start::Modern,
            width: 60,
            height: 36,
            nations: 3,
            max_firms: 1500,
            ..Default::default()
        });
        let set = MODELS.iter().find(|m| m.name == model).unwrap().set;
        for nation in 0..3 {
            apply(&mut t, nation, set);
        }
        while t.world.year < 2010.0 {
            t.advance();
        }
        assert!(t.world.money_error() < 1e-5);
        let b = t.branch();
        let (first, last) = (
            over(b, S::GdpPerHead, 1970.0, 1972.0),
            over(b, S::GdpPerHead, 2008.0, 2010.0),
        );
        assert!(last > first, "{model}: income fell from {first} to {last}");
        assert!(
            over(b, S::Inflation, 1980.0, 2010.0).abs() < 0.08,
            "{model}"
        );
    }
}

#[test]
fn household_debt_stays_finite_when_a_rich_nation_loses_its_technology() {
    let mut w = World::new(&Config {
        start: Start::Modern,
        ..Default::default()
    });
    run_to(&mut w, 1955.0);
    let mut regs: Vec<_> = w.regions.iter().filter(|r| r.owner == 0).cloned().collect();
    let n = &mut w.nations[0];
    n.home_debt = [0.0, 0.0, 0.0, 0.0, n.flows.gdp];
    n.tech = 0;
    for _ in 0..40 {
        n.run_homes(&mut regs, 0.05, 1.0);
        let debt: f64 = n.home_debt.iter().sum();
        assert!(n.home_debt.iter().all(|&d| d >= -1e-6 * n.flows.gdp));
        assert!(debt <= 1.5 * n.flows.gdp, "household debt ran to {debt:e}");
    }
}
