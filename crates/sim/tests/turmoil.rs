//! Faith, war, rebellion, crowds and disasters.

use econ_sim::map::NONE;
use econ_sim::policy::P;
use econ_sim::scenarios::{Base, Move, SCENARIOS};
use econ_sim::turmoil::{Chaos, Happening, Outcome};
use econ_sim::{Choice, Config, Start, Timeline, World};

fn small(start: Start, seed: u64) -> Config {
    Config {
        seed,
        start,
        width: 60,
        height: 36,
        nations: 6,
        max_firms: 1500,
        ..Default::default()
    }
}

fn run_to(w: &mut World, year: f64) {
    while w.year < year {
        w.step();
        w.events.clear();
    }
}

fn people(w: &World) -> f64 {
    let owned = w.regions.iter().filter(|r| r.owner != NONE);
    owned.map(|r| r.people()).sum()
}

/// Fails if money appeared from nowhere, people went negative or shares of faith do not add up.
fn check(w: &World, what: &str) {
    assert!(w.money_error() < 1e-6, "{what}: {}", w.money_error());
    for r in w.regions.iter().filter(|r| r.owner != NONE) {
        let faith: f32 = r.religion.iter().sum();
        assert!((faith - 1.0).abs() < 1e-2, "{what}: faith sums to {faith}");
        assert!(r.pop.iter().all(|q| q.n >= 0.0 && q.n.is_finite()));
        assert!((0.0..=1.0).contains(&r.unrest), "{what}: {}", r.unrest);
    }
    for (i, a) in w.nations.iter().enumerate() {
        for (j, b) in w.nations.iter().enumerate() {
            assert_eq!(a.pacts >> j & 1, b.pacts >> i & 1, "{what}: one-sided pact");
        }
    }
}

#[test]
fn every_event_runs_and_the_books_still_balance() {
    for (start, year) in [(Start::Industrial, 1853.0), (Start::Modern, 1972.0)] {
        let mut calm = World::new(&small(start, 1));
        run_to(&mut calm, year);
        for (what, name, _) in Happening::ALL {
            let mut w = calm.clone();
            w.cause(0, what);
            run_to(&mut w, year + 4.0);
            check(&w, name);
        }
    }
}

#[test]
fn a_cached_start_equals_a_fresh_one() {
    let cfg = small(Start::Modern, 77);
    let first = World::new(&cfg);
    // Other assumptions about the future share the past and must not leave traces in it.
    let mut other = cfg;
    other.chaos = Chaos::all(3.0);
    other.ai.mind_speed = 4.0;
    run_to(&mut World::new(&other), 1972.0);
    let again = World::new(&cfg);
    let bytes = |mut w: World| {
        run_to(&mut w, 1972.0);
        format!("{:?}{:?}", w.regions, w.turmoil)
    };
    assert_eq!(bytes(first), bytes(again));
}

#[test]
fn world_war_kills_and_leaves_a_league() {
    let mut w = World::new(&small(Start::Industrial, 3));
    run_to(&mut w, 1851.0);
    let mut calm = w.clone();
    calm.chaos.war = 0.0;
    w.cause(0, Happening::WorldWar);
    assert!(w.wars.len() >= 4);
    let mut worst = 0;
    while w.year < 1871.0 {
        w.step();
        worst = worst.max(w.turmoil.conflicts.iter().map(|c| c.world).max().unwrap());
    }
    run_to(&mut calm, 1871.0);
    assert!(worst >= 1);
    assert!(people(&w) < people(&calm));
    assert!(w.turmoil.league > 0.5 || w.turmoil.conflicts[0].end == 0.0);
}

#[test]
fn rebellions_end_in_more_than_one_way() {
    let mut ends = [0; 4];
    for seed in 1..=8 {
        let mut w = World::new(&small(Start::Industrial, seed));
        w.chaos.revolt = 5.0;
        run_to(&mut w, 1950.0);
        check(&w, "rebellious world");
        for r in &w.turmoil.ended {
            ends[r.outcome.unwrap() as usize] += 1;
        }
    }
    println!("{ends:?}");
    assert!(ends[Outcome::Crushed as usize] > 0);
    assert!(ends[Outcome::Independence as usize] + ends[Outcome::Revolution as usize] > 0);
}

#[test]
fn zero_chaos_means_no_wars_revolts_or_crazes() {
    let mut cfg = small(Start::Industrial, 2);
    cfg.chaos = Chaos::all(0.0);
    let mut w = World::new(&cfg);
    run_to(&mut w, 1930.0);
    let t = &w.turmoil;
    assert_eq!((t.conflicts.len(), t.ended.len()), (0, 0));
    assert_eq!((t.crazes, t.coups, t.assassinations), (0, 0, 0));
}

#[test]
fn a_nation_told_to_keep_the_peace_attacks_nobody() {
    for seed in 1..=4 {
        let mut w = World::new(&small(Start::Industrial, seed));
        w.set_policy(0, P::Aggression, Some(0.0));
        w.set_policy(0, P::Alliances, Some(0.0));
        w.nations[0].pacts = 0;
        for _ in 0..400 {
            w.step();
            // A breakaway state can take the place of a dead nation.
            if !w.nations[0].alive {
                break;
            }
            assert!(w.wars.iter().all(|x| x.attacker != 0));
            assert_eq!(w.nations[0].pacts, 0);
        }
    }
}

#[test]
fn replays_ignore_events_that_need_rivals() {
    let mut w = World::new(&Base::America.config(1));
    let mut same = w.clone();
    w.cause(0, Happening::WorldWar);
    w.cause(0, Happening::Coup);
    run_to(&mut w, 2026.0);
    run_to(&mut same, 2026.0);
    assert_eq!(w.nations[0].stats, same.nations[0].stats);
}

#[test]
fn every_scenario_plays_and_differs_from_the_usual_course() {
    for base in Base::ALL.into_iter().filter(|b| *b != Base::Ancient) {
        let mut t = Timeline::new(base.config(1));
        for x in SCENARIOS.iter().filter(|x| x.base == base) {
            x.run(&mut t, base.split() + 2.5);
            check(&t.world, x.name);
            let made = t.branch().decisions.len();
            assert!(made > 0, "{} made no choices", x.name);
        }
    }
    let known = |m: &Move| !matches!(m, Move::Do(w) | Move::Every(w) if w.name().is_empty());
    assert!(SCENARIOS
        .iter()
        .all(|x| x.moves.iter().all(|m| known(&m.1))));
}

#[test]
fn events_are_saved_and_replayed() {
    let mut t = Timeline::new(small(Start::Modern, 4));
    for _ in 0..12 {
        t.advance();
    }
    t.decide(Choice::Event {
        nation: 0,
        what: Happening::Volcano,
    });
    t.decide(Choice::Event {
        nation: 0,
        what: Happening::Separatists,
    });
    for _ in 0..24 {
        t.advance();
    }
    let path = std::env::temp_dir().join(format!("econ-events-{}", std::process::id()));
    t.save(&path).unwrap();
    let back = Timeline::load(&path).unwrap();
    std::fs::remove_file(&path).unwrap();
    assert_eq!(
        format!("{:?}", back.world.regions),
        format!("{:?}", t.world.regions)
    );
}

#[test]
fn slavery_ends_within_years_where_the_law_ends_it() {
    let play = |legal: f64| {
        let mut w = World::new(&small(Start::StoneAge, 3));
        // Nations born in a revolt would make laws of their own.
        (w.chaos.revolt, w.chaos.war) = (0.0, 0.0);
        for n in &mut w.nations {
            n.overrides[P::Slavery as usize] = Some(legal);
        }
        run_to(&mut w, 1.0);
        for r in w.regions.iter_mut().filter(|r| r.owner != NONE) {
            r.enslaved = 0.3;
        }
        run_to(&mut w, 40.0);
        check(&w, "slavery");
        let all = w.regions.iter().filter(|r| r.owner != NONE);
        all.map(|r| r.enslaved).fold(0.0, f64::max)
    };
    assert!(play(1.0) > 0.15);
    assert_eq!(play(0.0), 0.0);
}

#[test]
fn colonies_pay_tribute_and_the_books_balance() {
    // One nation takes a colony by hand, and the two worlds differ only in how it is ruled.
    let play = |rule: f64| {
        let mut w = World::new(&small(Start::Industrial, 2));
        let n = &mut w.nations[0];
        n.overrides[P::ColonyRule as usize] = Some(rule);
        let home = n.capital;
        let id = w.regions.iter().position(|r| r.owner == 0 && r.id != home);
        let id = id.unwrap();
        w.regions[id].colony = true;
        let end = w.year + 25.0;
        run_to(&mut w, end);
        check(&w, "colony");
        (
            w.regions[id].literacy,
            w.regions[id].colony,
            w.nations[0].stats.clone(),
        )
    };
    let (squeezed, equal) = (play(1.0), play(0.0));
    if squeezed.1 && equal.1 {
        assert!(squeezed.0 < equal.0, "{} {}", squeezed.0, equal.0);
    }
    assert!(squeezed.2 != equal.2);
}

#[test]
fn a_scramble_makes_colonies_overseas() {
    let mut w = World::new(&Base::Industrial.config(1));
    let strongest = (0..w.nations.len())
        .max_by(|&a, &b| {
            let size = |i: usize| w.nations[i].flows.gdp * w.nations[i].exchange;
            size(a).total_cmp(&size(b))
        })
        .unwrap();
    w.cause(strongest, Happening::Scramble);
    let won = w.regions.iter().filter(|r| r.colony);
    assert!(won.clone().count() > 0);
    assert!(won.clone().all(|r| r.owner as usize == strongest));
    let end = w.year + 5.0;
    run_to(&mut w, end);
    check(&w, "scramble");
}

#[test]
fn poor_nations_learn_cures_from_rich_ones() {
    let mut w = World::new(&small(Start::Modern, 4));
    // One nation forgets its science but keeps in touch with the others.
    w.nations[1].tech &= 0xffff;
    w.nations[1].cures = 0.0;
    let end = w.year + 30.0;
    run_to(&mut w, end);
    assert!(w.nations[1].cures > 0.1, "{}", w.nations[1].cures);
}

#[test]
fn guesses_change_the_result_and_reach_new_nations() {
    use econ_sim::guess::{Guesses, G};
    let run = |times: f64| {
        let mut guess = Guesses::default();
        guess.set(G::Rivalry, times);
        let mut w = World::new(&Config {
            guess,
            ..small(Start::StoneAge, 6)
        });
        run_to(&mut w, 500.0);
        assert!(w.nations.iter().all(|n| n.guess == guess));
        w
    };
    assert_ne!(people(&run(1.0)), people(&run(1.5)));
}

#[test]
fn a_story_of_your_own_is_compared_with_the_usual_course() {
    use econ_sim::scenarios::try_out;
    use econ_sim::stats::S;
    use std::sync::atomic::{AtomicBool, AtomicUsize};
    let (done, stop) = (AtomicUsize::new(0), AtomicBool::new(false));
    let run = |moves: &[(f64, Move)], stop: &AtomicBool| {
        try_out(
            Base::Modern,
            moves,
            &[S::GdpPerHead, S::TradeShare],
            2,
            &done,
            stop,
        )
    };
    let same = run(&[], &stop);
    assert!(same.changes.iter().flatten().flatten().all(|x| *x == 0.0));
    let closed = run(&[(1.0, Move::All(P::Openness, 0.0))], &stop);
    assert_eq!(closed.worlds, 2);
    assert!(closed.changes[1].last().unwrap()[1] < -0.02);
    stop.store(true, std::sync::atomic::Ordering::Relaxed);
    assert_eq!(run(&[], &stop).worlds, 0);
}

#[test]
fn owners_weaken_laws_that_cost_them() {
    let mut w = World::new(&Base::America.config(1));
    w.nations[0].overrides[P::WealthTax as usize] = Some(0.03);
    run_to(&mut w, 2040.0);
    let n = &w.nations[0];
    assert!(n.lobby > 0.0);
    assert!(n.p(P::WealthTax) < 0.03, "{}", n.p(P::WealthTax));
}
