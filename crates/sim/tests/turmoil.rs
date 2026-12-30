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
