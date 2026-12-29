//! The projection of America today: its start, its books and the direction of its rules.

use econ_sim::experiments::{apply, REFORMS, REFORM_YEAR};
use econ_sim::history::History;
use econ_sim::local::NOW;
use econ_sim::policy::{ALL, P, POLICIES};
use econ_sim::rules::RULES;
use econ_sim::stats::S;
use econ_sim::{Config, Start, Timeline};

/// Mean of a statistic over `from..until`, averaged over a few seeds.
fn mean(set: &[(P, f64)], s: S, from: f64, until: f64) -> f64 {
    let runs: Vec<f64> = std::thread::scope(|sc| {
        let h: Vec<_> = (1..=4)
            .map(|seed| {
                sc.spawn(move || {
                    let mut cfg = Config::replay(History::Today);
                    (cfg.seed, cfg.future.risk) = (seed, 0.0);
                    let mut t = Timeline::new(cfg);
                    apply(&mut t, 0, set);
                    let (mut sum, mut n) = (0.0, 0.0);
                    while t.world.year < until {
                        t.advance();
                        if t.world.year > from {
                            sum += t.world.nations[0].stats[s as usize] as f64;
                            n += 1.0;
                        }
                    }
                    assert!(t.world.money_error() < 1e-6);
                    sum / n
                })
            })
            .collect();
        h.into_iter().map(|x| x.join().unwrap()).collect()
    });
    runs.iter().sum::<f64>() / runs.len() as f64
}

#[test]
fn starts_like_2025() {
    let t = Timeline::new(Config::replay(History::Today));
    let n = &t.world.nations[0];
    let at = |s: S| n.stats[s as usize] as f64;
    assert!((at(S::DebtRatio) - 0.99).abs() < 0.03);
    assert!((at(S::Unemployment) - 0.043).abs() < 0.02);
    assert!((at(S::Inflation) - 0.027).abs() < 0.015);
    // Between taxes alone (OECD, 26.2%) and every kind of state income (33.9%, unofficial).
    let receipts = at(S::TaxShare);
    assert!(receipts > 0.262 && receipts < 0.339, "{receipts}");
    // IMF, whole government.
    assert!((at(S::Deficit) - 0.068).abs() < 0.015);
    assert!((at(S::NuclearPower) - 0.177).abs() < 0.01);
    assert!((at(S::Elderly) - 0.184).abs() < 0.001);
}

#[test]
fn looser_zoning_adds_homes_and_lowers_rents() {
    let loose = [(P::Zoning, 0.1)];
    let strict = [(P::Zoning, 0.6)];
    let rent = |set: &[(P, f64)]| mean(set, S::Rent, 2040.0, 2045.0);
    let (low, now, high) = (rent(&loose), rent(&[]), rent(&strict));
    assert!(low < 0.98 * now, "loose {low}, now {now}");
    assert!(high > 1.01 * now, "strict {high}, now {now}");
}

#[test]
fn higher_taxes_lower_the_debt() {
    let up = [(P::IncomeTax, 0.30)];
    let down = [(P::IncomeTax, 0.15)];
    let debt = |set: &[(P, f64)]| mean(set, S::DebtRatio, 2034.0, 2036.0);
    assert!(debt(&up) < debt(&down) - 0.1);
}

#[test]
fn a_lasting_surplus_does_not_starve_the_economy() {
    let rich = REFORMS.iter().find(|r| r.name == "Tax the rich").unwrap();
    assert!(mean(rich.set, S::Unemployment, 2052.0, 2057.0) < 0.12);
}

#[test]
fn bans_on_new_plants_keep_the_air_dirty() {
    let ban = [(P::SolarBans, 0.8), (P::NuclearBan, 1.0)];
    let deaths = |set: &[(P, f64)]| mean(set, S::AirDeaths, 2039.0, 2040.0);
    assert!(deaths(&ban) > 1.05 * deaths(&[]));
}

#[test]
fn rules_and_reforms_are_within_bounds() {
    let sets = REFORMS.iter().flat_map(|r| r.set).chain(NOW);
    for &(p, v) in sets {
        let d = &POLICIES[p as usize];
        assert!((d.min..=d.max).contains(&v), "{} at {v}", d.name);
    }
    assert_eq!(ALL.len(), POLICIES.len());
}

#[test]
fn reforms_run_as_branches_from_2027() {
    let mut t = Timeline::new(Config::replay(History::Today));
    let tax = REFORMS.iter().find(|r| r.name == "Tax rise").unwrap();
    tax.run(&mut t, 2030.0);
    assert_eq!(t.branches.len(), 2);
    assert_eq!(t.branch().name, "Tax rise");
    assert!((t.branch().fork_year - REFORM_YEAR).abs() < 0.01);
    assert!(t.world.year >= 2030.0 - 1e-6);
    let raised = t.world.nations[0].p(P::IncomeTax);
    t.switch(0);
    assert!((raised - t.world.nations[0].p(P::IncomeTax) - 0.05).abs() < 1e-6);
}

#[test]
fn books_balance_with_every_rule_at_an_extreme() {
    for (history, high) in [(true, false), (true, true), (false, false), (false, true)] {
        let mut cfg = Config::replay(History::Today);
        if !history {
            cfg = Config {
                start: Start::AiEra,
                ..Config::default()
            };
        }
        let mut t = Timeline::new(cfg);
        let set: Vec<(P, f64)> = RULES
            .iter()
            .map(|r| {
                let d = &POLICIES[r.p as usize];
                (r.p, if high { d.max } else { d.min })
            })
            .collect();
        apply(&mut t, 0, &set);
        let end = t.world.year + 6.0;
        while t.world.year < end {
            t.advance();
        }
        assert!(t.world.money_error() < 1e-6);
        assert!(t.world.nations[0].stats.iter().all(|x| x.is_finite()));
        assert!(t.world.nations[0].stats[S::GdpPerHead as usize] > 100.0);
    }
}

#[test]
fn rules_have_no_effect_until_they_change() {
    for cfg in [Config::replay(History::Today), Config::default()] {
        let mut t = Timeline::new(cfg);
        for _ in 0..36 {
            t.advance();
        }
        for n in t.world.nations.iter().filter(|n| n.alive) {
            for r in RULES {
                assert_eq!(n.rules.felt(r.p), 0.0, "{}", POLICIES[r.p as usize].name);
            }
        }
    }
}

#[test]
fn ai_rules_slow_ai_and_make_it_safer() {
    let strict = [
        (P::AiTesting, 1.0),
        (P::ComputeLimit, 1.0),
        (P::HumanSignoff, 1.0),
    ];
    let at = |set: &[(P, f64)], s: S| mean(set, s, 2044.0, 2045.0);
    assert!(at(&strict, S::AiOffice) < 0.95 * at(&[], S::AiOffice));
    assert!(at(&strict, S::AiAccident) < 0.5 * at(&[], S::AiAccident));
}

#[test]
fn subsidies_cost_money() {
    let gift = [(P::FactoryAid, 0.02), (P::FarmAid, 0.01)];
    let at = |set: &[(P, f64)], s: S| mean(set, s, 2038.0, 2040.0);
    assert!((at(&gift, S::FirmAid) - at(&[], S::FirmAid) - 0.0281).abs() < 1e-3);
    assert!(at(&gift, S::Deficit) > at(&[], S::Deficit) + 0.01);
}

fn today(set: &[(P, f64)], until: f64) -> Timeline {
    let mut cfg = Config::replay(History::Today);
    cfg.future.risk = 0.0;
    let mut t = Timeline::new(cfg);
    apply(&mut t, 0, set);
    while t.world.year < until {
        t.advance();
    }
    t
}

#[test]
fn laws_wait_for_congress_when_asked() {
    let tax = POLICIES[P::ProfitTax as usize].max.min(0.35);
    let set = [(P::LawFights, 1.0), (P::ProfitTax, tax)];
    let t = today(&set, 2025.2);
    let n = &t.world.nations[0];
    let l = n.local.as_ref().unwrap();
    assert!((n.p(P::ProfitTax) - tax).abs() > 0.01);
    assert_eq!(l.politics.bills.len(), 1);
    let t = today(&set[1..], 2025.2);
    assert!((t.world.nations[0].p(P::ProfitTax) - tax).abs() < 0.01);
}

#[test]
fn states_cut_in_slumps_unless_they_may_borrow() {
    let slump = |borrow: bool| {
        let mut set = vec![
            (P::Military, 0.0),
            (P::Pensions, 0.02),
            (P::StateGrants, 0.0),
        ];
        if borrow {
            set.push((P::BalancedBudgets, 0.0));
        }
        let t = today(&set, 2029.0);
        let l = t.world.nations[0].local.as_ref().unwrap();
        (l.states.cut + l.states.raised, l.states.debt(l))
    };
    let (strict, free) = (slump(false), slump(true));
    assert!(strict.0 > free.0, "{strict:?} {free:?}");
    assert!(strict.1 < free.1, "{strict:?} {free:?}");
    let t = today(&[(P::StateGrants, 0.06)], 2029.0);
    let l = t.world.nations[0].local.as_ref().unwrap();
    assert!(l.states.cut < -0.01, "{}", l.states.cut);
}

#[test]
fn people_follow_the_census_projection() {
    let t = today(&[], 2035.0);
    let l = t.world.nations[0].local.as_ref().unwrap();
    // The Budget Office sees slow growth and more old people by 2035.
    let all = l.cohorts.all();
    assert!((338.0..362.0).contains(&all), "{all}");
    let old = l.cohorts.old();
    assert!((0.195..0.235).contains(&old), "{old}");
    let c = l.health.cover;
    let sum = c.job + c.own + c.medicaid + c.medicare + c.other + c.none;
    assert!((sum - 1.0).abs() < 1e-9, "{sum}");
}

#[test]
fn a_tariff_on_china_moves_imports_elsewhere() {
    let at = |set: &[(P, f64)]| {
        let t = today(set, 2029.0);
        let q = t.world.nations[0].local.as_ref().unwrap().partners.clone();
        (q.imports, q.lost())
    };
    let (base, more) = (at(&[]), at(&[(P::TariffChina, 0.6)]));
    assert!(more.0[0] < 0.8 * base.0[0]);
    assert!(more.0[5] > base.0[5]);
    assert!((more.0.iter().sum::<f64>() - 1.0).abs() < 1e-6);
    assert!(more.1 > base.1);
}

#[test]
fn elections_come_every_two_years_and_repeat() {
    let of = |set: &[(P, f64)]| {
        let t = today(set, 2033.0);
        let p = &t.world.nations[0].local.as_ref().unwrap().politics;
        (p.house, p.senate, p.president, p.next)
    };
    let a = of(&[]);
    assert_eq!(a, of(&[]));
    assert!((a.3 - 2034.83).abs() < 0.1, "{}", a.3);
}

/// Runs with bad luck switched on, where trouble with the public debt shows first.
fn unlucky(set: &[(P, f64)], until: f64) -> Vec<Timeline> {
    std::thread::scope(|sc| {
        let h: Vec<_> = (1..=6)
            .map(|seed| {
                sc.spawn(move || {
                    let mut cfg = Config::replay(History::Today);
                    cfg.seed = seed;
                    let mut t = Timeline::new(cfg);
                    apply(&mut t, 0, set);
                    while t.world.year < until {
                        t.advance();
                    }
                    t
                })
            })
            .collect();
        h.into_iter().map(|x| x.join().unwrap()).collect()
    })
}

#[test]
fn current_law_stays_near_the_official_forecast() {
    let runs = unlucky(&[], 2055.0);
    let mean = |s: S| {
        let x = runs.iter().map(|t| t.world.nations[0].stats[s as usize]);
        x.sum::<f32>() as f64 / runs.len() as f64
    };
    // The Budget Office expects debt of 172% and interest of 6.8%.
    let (debt, interest) = (mean(S::DebtRatio), mean(S::Interest));
    assert!((1.2..2.0).contains(&debt), "{debt}");
    assert!((0.05..0.11).contains(&interest), "{interest}");
}

#[test]
fn a_broke_state_does_not_end_the_economy() {
    for t in unlucky(&[(P::Ubi, 0.1)], 2055.0) {
        let worst = |s: S, f: fn(f32, f32) -> f32| {
            let rows = t.branch().rows.iter().skip(24);
            rows.filter_map(|r| Timeline::value(r, Some(0), s))
                .map(|v| v as f32)
                .reduce(f)
                .unwrap()
        };
        let (idle, prices) = (
            worst(S::Unemployment, f32::max),
            worst(S::Inflation, f32::min),
        );
        assert!(idle < 0.5, "unemployment {idle}");
        assert!(prices > -0.25, "inflation {prices}");
    }
}

#[test]
fn a_filibuster_slows_the_winners() {
    let rules = |set: &[(P, f64)]| -> Vec<f64> {
        let runs = unlucky(set, 2050.0);
        runs.iter()
            .map(|t| t.world.nations[0].p(P::AirRules))
            .collect()
    };
    let base = rules(&[]);
    let reach = |votes: f64| -> f64 {
        let x = rules(&[(P::PartyAgenda, 1.0), (P::Filibuster, votes)]);
        x.iter().zip(&base).map(|(a, b)| (a - b).abs()).sum()
    };
    let (with, without) = (reach(1.0), reach(0.0));
    assert!(with > 0.0);
    assert!(without > 1.5 * with, "{with} against {without}");
}
