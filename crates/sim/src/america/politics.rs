//! Congress, presidents, elections and courts.
//!
//! By default laws change the moment somebody chooses, so projections of current law stay clean.
//! [`P::LawFights`] makes federal changes wait for votes, and [`P::PartyAgenda`] lets the winners
//! of elections move the law on their own.

use crate::local::Local;
use crate::policy::{P, POLICIES};
use crate::rng::Rng;
use crate::rules::{rule_of, Ch};
use crate::types::*;
use serde::{Deserialize, Serialize};

/// Seats that end a filibuster.
const SIXTY: f64 = 0.6;

/// What each party moves the law toward when it holds the White House and Congress. The second
/// number is for Democrats, and Republicans go the other way. Sizes are judged from platforms.
#[rustfmt::skip]
const AGENDA: &[(P, f64)] = &[
    (P::ProfitTax, 0.03), (P::TopTax, 0.03), (P::ChildCredit, 0.003), (P::InsuranceAid, 0.0015),
    (P::Childcare, 0.002), (P::GreenSubsidy, 0.0015), (P::CleanStandard, 0.1), (P::Tariff, -0.03),
    (P::Migrants, 0.001), (P::Deportations, -0.0005), (P::Unions, 0.01), (P::Regulation, 0.07),
    (P::Antitrust, 0.1), (P::AiTesting, 0.2), (P::AirRules, 0.2), (P::Military, -0.002),
    (P::MinWage, 0.08), (P::Drilling, -0.2), (P::TaxPolice, 0.0001), (P::WorkTests, -0.2),
    (P::EqualPay, 0.2), (P::StudentPayments, -0.2), (P::NetNeutrality, 0.5),
];

/// Policies that Democrats tend to raise. Those in the second list are raised by Republicans.
/// Anything else finds friends and foes in both parties.
#[rustfmt::skip]
const LEFT: &[P] = &[
    P::IncomeTax, P::WealthTax, P::CarbonTax, P::Regulation, P::Unions, P::Education, P::Health,
    P::Unemployment, P::Ubi, P::NegativeTax, P::Checks, P::WageSubsidy, P::JobGuarantee, P::Pensions,
    P::ElderCare, P::EstateTax, P::DividendTax, P::BuybackTax, P::MinimumTax, P::FoodStamps,
    P::WorkBonus, P::Overtime, P::GigRules, P::PaidLeave, P::SickLeave, P::WorkSafety, P::WorkerBoards,
    P::PublicInsurance, P::MedicaidReach, P::DrugPrices, P::PreK, P::CollegeAid, P::DebtRelief,
    P::AiLiability, P::AiDecisions, P::Privacy, P::AutomationTax, P::PlantCarbon, P::WaterRules,
    P::CarRules, P::ApplianceRules, P::MethaneRules, P::LegalStatus, P::GunRules, P::RentAid,
    P::PublicHomes, P::Transit, P::StateGrants, P::HospitalPrices, P::CoverageMandate,
    P::CampaignLimits, P::Territories, P::TribalLand, P::StressTests, P::ShadowRules, P::CardCap,
    P::DeathGains, P::RoadTolls, P::CleanPipes, P::HomelessAid, P::LongCare, P::SchoolMeals,
    P::TeacherPay, P::ForeignStudents, P::PayPosting, P::WorkerWatch, P::AgentRules, P::AiNotice,
    P::AiArms, P::CourtTerms, P::NewStates, P::FreshStart,
];
#[rustfmt::skip]
const RIGHT: &[P] = &[
    P::Expensing, P::PensionCut, P::RetirementAge, P::PensionGrowth, P::SolarTariffs, P::DebtCeiling,
    P::FossilAid, P::GasExports, P::MedicareAge, P::AiPatchwork, P::FedPressure, P::BuyAmerican,
    P::TariffChina, P::TariffEu, P::TariffMexico, P::TariffCanada, P::TariffJapan, P::TariffRest,
    P::SchoolVouchers, P::Filibuster, P::TipBreak, P::SkillFee, P::ForeignOwners,
];

/// Which party wants more of a policy: 1 for Democrats, -1 for Republicans, 0 for neither.
pub fn side(p: P) -> f64 {
    if let Some(x) = AGENDA.iter().find(|x| x.0 == p) {
        x.1.signum()
    } else if LEFT.contains(&p) {
        1.0
    } else if RIGHT.contains(&p) {
        -1.0
    } else {
        0.0
    }
}

/// Whether Washington decides, and not states or cities.
pub fn federal(p: P) -> bool {
    match rule_of(p) {
        Some(r) => r.who.starts_with("Federal") || r.who.starts_with("All"),
        None => !matches!(POLICIES[p as usize].group, "City rules" | "State rules"),
    }
}

/// A chosen change that still waits for a vote.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Bill {
    pub policy: P,
    pub goal: f64,
    pub since: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Politics {
    /// 1 for a Democrat, -1 for a Republican.
    pub president: f64,
    /// Democratic share of seats.
    pub house: f64,
    pub senate: f64,
    /// Share of Democratic appointees on the highest court.
    pub court: f64,
    /// Share of people who approve of the president.
    pub approval: f64,
    /// Years the party has held the White House in a row.
    pub years_in: f64,
    /// Year of the next election.
    pub next: f64,
    /// Where the agenda of the winners stands, 1 for all that Democrats want.
    pub agenda: f64,
    pub bills: Vec<Bill>,
    pub passed: u32,
    pub struck: u32,
    /// Weeks left of a government shutdown.
    pub shut: f64,
    /// Real output per person and unemployment at the last election.
    last: [f64; 2],
    dice: Rng,
    /// Seed for votes, drawn apart so that waiting laws do not change elections.
    seed: u64,
}

impl Politics {
    pub fn new(seed: u64) -> Self {
        Self {
            president: -1.0,
            house: 0.494,
            senate: 0.47,
            court: 1.0 / 3.0,
            approval: 0.45,
            years_in: 0.0,
            next: 2026.0 + 10.0 / 12.0,
            agenda: 0.0,
            bills: Vec::new(),
            passed: 0,
            struck: 0,
            shut: 0.0,
            last: [0.0; 2],
            dice: Rng::new(seed ^ 0xe1ec),
            seed: seed ^ 0xb111,
        }
    }

    /// Share of the three seats of power that a side holds, 0 to 1.
    fn holds(&self, side: f64) -> f64 {
        let has = |x: f64| ((x - 0.5) * side > 0.0) as u8 as f64;
        0.4 * (self.president * side > 0.0) as u8 as f64
            + 0.3 * has(self.house)
            + 0.3 * has(self.senate)
    }

    /// What a filibuster leaves of a change that `side` wants. Budgets need only 51 votes.
    fn blocked(&self, p: P, side: f64, filibuster: f64) -> f64 {
        let seats = if side > 0.0 {
            self.senate
        } else {
            1.0 - self.senate
        };
        let d = &POLICIES[p as usize];
        let money = d.unit == "% GDP" || matches!(d.group, "Taxes" | "Spending" | "Tax rules");
        if seats < SIXTY && !money {
            1.0 - 0.7 * filibuster
        } else {
            1.0
        }
    }

    /// Yearly rate at which a change of policy gets through Congress. `up` is its direction and
    /// `size` its share of the range of the policy.
    pub fn pass_rate(&self, p: P, up: f64, size: f64, filibuster: f64, limits: f64) -> f64 {
        let s = side(p) * up;
        let base = if s == 0.0 {
            // Studies find about a third fewer large laws when power is divided.
            let split = self.holds(1.0) > 0.0 && self.holds(1.0) < 1.0;
            if split {
                0.30
            } else {
                0.45
            }
        } else {
            let share = self.holds(s);
            let blocked = self.blocked(p, s, filibuster);
            if share > 0.99 {
                1.1 * blocked
            } else {
                0.02 + 0.13 * share
            }
        };
        // Firms pay for lobbyists against what costs them.
        let business = matches!(
            POLICIES[p as usize].group,
            "Business law"
                | "Credit rules"
                | "Energy and pollution rules"
                | "AI rules"
                | "Health rules"
        );
        let lobby = if business { 0.6 + 0.4 * limits } else { 1.0 };
        base * lobby / (1.0 + 2.0 * size)
    }

    pub fn holder(&self) -> &'static str {
        if self.president > 0.0 {
            "Democrat"
        } else {
            "Republican"
        }
    }
}

impl Nation {
    /// Decides whether a chosen level of a policy is law yet. Returns the level in force.
    pub(crate) fn pass_law(&mut self, p: P, goal: f64, year: f64, dt: f64) -> f64 {
        let now = self.p(p);
        let fights = self.p(P::LawFights);
        let (filibuster, limits) = (self.p(P::Filibuster), self.p(P::CampaignLimits));
        let own = matches!(p, P::LawFights | P::PartyAgenda);
        let Some(l) = &mut self.local else {
            return goal;
        };
        let o = &mut l.politics;
        if fights <= 0.0 || own || !federal(p) || (goal - now).abs() < 1e-12 {
            o.bills.retain(|b| b.policy != p);
            return goal;
        }
        let d = &POLICIES[p as usize];
        let size = ((goal - now) / (d.max - d.min)).abs();
        let at = match o.bills.iter().position(|b| b.policy == p) {
            Some(i) => i,
            None => {
                o.bills.push(Bill {
                    policy: p,
                    goal,
                    since: year,
                });
                o.bills.len() - 1
            }
        };
        o.bills[at].goal = goal;
        let rate = o.pass_rate(p, (goal - now).signum(), size, filibuster, limits) / fights;
        // A roll that depends only on the date and the policy keeps all other luck unchanged.
        let step = (year * 12.0).round() as u64;
        let mut dice = Rng::new(o.seed ^ step.wrapping_mul(1009) ^ (p as u64) << 32);
        if !dice.event(rate, dt) {
            return now;
        }
        // Courts strike down about one in eight, more when the judges lean the other way.
        let against = match side(p) * (goal - now).signum() {
            s if s > 0.0 => 1.0 - o.court,
            s if s < 0.0 => o.court,
            _ => 0.3,
        };
        let name = d.name;
        if dice.f() < 0.22 * against * fights {
            o.struck += 1;
            self.log
                .push((EventKind::Politics, format!("lost a law in court: {name}")));
            return now;
        }
        o.bills.remove(at);
        o.passed += 1;
        self.log
            .push((EventKind::Politics, format!("passed a law: {name}")));
        goal
    }

    /// Change that the party in power makes to a policy nobody has set by hand.
    pub(crate) fn agenda(&self, p: P) -> f64 {
        let on = self.p(P::PartyAgenda);
        match &self.local {
            Some(l) if on > 0.0 => {
                let o = &l.politics;
                let left = o.blocked(p, o.agenda, self.p(P::Filibuster));
                AGENDA
                    .iter()
                    .find(|x| x.0 == p)
                    .map_or(0.0, |x| x.1 * o.agenda * on * left)
            }
            _ => 0.0,
        }
    }

    pub(crate) fn run_politics(
        &mut self,
        l: &mut Local,
        people: f64,
        jobless: f64,
        year: f64,
        dt: f64,
    ) {
        let (renews, fair) = (self.p(P::SafeBudget), self.p(P::FairMaps));
        let (terms, states) = (self.p(P::CourtTerms), self.p(P::NewStates));
        let o = &mut l.politics;
        let rich = self.flows.real_gdp / people;
        if o.last[0] <= 0.0 {
            o.last = [rich, jobless];
        }
        let since = 2.0 - (o.next - year).clamp(0.0, 1.9);
        let growth = (rich / o.last[0].max(1e-9)).ln() / since.max(0.1);
        let mood = 1.5 * (growth.clamp(-0.05, 0.05) - 0.015)
            - 1.5 * (jobless - o.last[1])
            - 1.5 * (self.inflation - 0.025).max(0.0);
        // Presidents lose support with time.
        let goal = 0.46 + mood - 0.008 * o.years_in.min(8.0) - 0.15 * (1.0 - self.legitimacy);
        o.approval += (goal.clamp(0.2, 0.75) - o.approval) * ease(1.5, dt);
        o.years_in += dt;
        if year + dt > o.next {
            let (a, b, c) = (o.dice.normal(), o.dice.normal(), o.dice.normal());
            let own = o.president;
            let general = (o.next / 4.0).fract() < 0.25;
            if (o.next - 2026.83).abs() < 0.1 {
                // This one has been held: Democrats won both houses.
                (o.house, o.senate) = (0.53, 0.54);
            } else {
                let mut push = own * (0.35 * (o.approval - 0.47));
                if general {
                    // One more term in a row costs the party about two points.
                    let tired = if o.years_in > 7.0 { 0.025 } else { -0.01 };
                    let vote = 0.5 + push - own * tired + 0.022 * a;
                    let won = if vote > 0.5 { 1.0 } else { -1.0 };
                    if won != own {
                        o.years_in = 0.0;
                    }
                    o.president = won;
                    push = 0.6 * (vote - 0.5);
                } else {
                    // The president's party has lost seats in nearly every midterm.
                    push -= own * 0.03;
                }
                // Drawn maps make most seats safe, so fewer change hands.
                let swing = 1.3 * (1.0 + 0.3 * (fair - 0.25));
                o.house =
                    (0.5 + 0.25 * (o.house - 0.5) + swing * push + 0.02 * b).clamp(0.38, 0.62);
                // A third of the Senate is up each time.
                o.senate = (0.65 * o.senate
                    + 0.35 * (0.485 + 0.02 * states + 2.0 * push + 0.05 * c))
                    .clamp(0.36, 0.64);
            }
            let party = |x: f64| if x > 0.5 { "Democrats" } else { "Republicans" };
            self.log.push((
                EventKind::Politics,
                format!(
                    "voted: a {} president, {} in the House, {} in the Senate",
                    o.holder(),
                    party(o.house),
                    party(o.senate)
                ),
            ));
            o.last = [rich, jobless];
            o.next += 2.0;
        }
        // Budgets run out on 1 October. Offices closed for weeks in 2013, 2018 to 2019 and 2025.
        let split = o.holds(1.0) > 0.0 && o.holds(1.0) < 1.0;
        if (year - 0.75).floor() < (year + dt - 0.75).floor() {
            let (luck, weeks) = (o.dice.f(), o.dice.f());
            let odds = if split { 0.35 } else { 0.15 } * (1.0 - renews);
            if luck < odds {
                o.shut = 2.0 + 4.0 * weeks;
                self.log.push((
                    EventKind::Politics,
                    format!("closed federal offices for {:.0} weeks", o.shut),
                ));
            }
        }
        // The Budget Office puts the lasting loss of six weeks at $11 billion.
        let closed = (o.shut / (52.0 * dt)).min(1.0);
        o.shut = (o.shut - 52.0 * dt).max(0.0);
        o.approval -= 0.01 * closed;
        l.push(Ch::Output, -0.004 * closed);
        let o = &mut l.politics;
        // A seat on the court opens about every other year.
        o.court += (0.5 + 0.5 * o.president - o.court) * ease(0.04 * (1.0 + 0.4 * terms), dt);
        // The base is the law as Republicans left it in 2025, so their full control changes less.
        let goal = if o.holds(1.0) > 0.99 {
            1.0
        } else if o.holds(-1.0) > 0.99 {
            -0.5
        } else {
            0.25 * o.president.max(0.0)
        };
        o.agenda += (goal - o.agenda) * ease(0.6, dt);
    }
}
