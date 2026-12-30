//! Replays of real periods. A period sets up a country like the United States of that time, then
//! applies what its government did and the shocks that hit it on their real dates.
//!
//! Only the long-run growth trend is taken from the data. Booms, slumps, prices and jobs come from
//! the model, so they can be compared with the record. A choice made by the player always wins over
//! the script, which is how "what if" runs work.

use crate::local::NOW;
use crate::policy::P;
use crate::rules::RULES;
use crate::stats::S;
use crate::tech::{up_to_era, T};
use crate::timeline::{Branch, Choice, Timeline};
use crate::types::*;
use crate::world::Start;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum History {
    Gilded,
    Depression,
    Postwar,
    Recent,
    /// From 2025 on, under the laws of 2025. Compared with official forecasts instead of a record.
    Today,
    Britain,
    Germany,
    Japan,
    Russia,
}

/// How a data series is lined up with a simulated one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scale {
    /// Same unit, compared directly.
    Level,
    /// Both set to 100 in the first shared year.
    Index,
}

pub struct Match {
    pub series: &'static str,
    pub stat: S,
    pub scale: Scale,
}

const fn m(series: &'static str, stat: S, scale: Scale) -> Match {
    Match {
        series,
        stat,
        scale,
    }
}

/// Series that can be compared with the record, where the data has them.
pub const MATCHES: &[Match] = &[
    m("real_gdp_per_head", S::GdpPerHead, Scale::Index),
    m("unemployment", S::Unemployment, Scale::Level),
    m("price_level", S::PriceLevel, Scale::Index),
    m("cpi_inflation", S::Inflation, Scale::Level),
    m("policy_rate", S::InterestRate, Scale::Level),
    m("investment_to_gdp", S::Investment, Scale::Level),
    m("debt_held_by_public_to_gdp", S::DebtRatio, Scale::Level),
    m("debt_to_gdp", S::DebtRatio, Scale::Level),
    m("household_debt_to_gdp", S::HomeDebt, Scale::Level),
    m("gini", S::Gini, Scale::Level),
    m("labor_share", S::LaborShare, Scale::Level),
];

/// How well one series was reproduced.
#[derive(Clone, Debug)]
pub struct Score {
    pub series: &'static str,
    pub stat: S,
    pub scale: Scale,
    /// Year, real value, simulated value.
    pub points: Vec<(f64, f64, f64)>,
    /// Root mean square gap, in the unit of the series.
    pub error: f64,
    /// Correlation of year to year changes.
    pub moves: f64,
}

impl History {
    pub const ALL: [History; 4] = [
        History::Gilded,
        History::Depression,
        History::Postwar,
        History::Recent,
    ];

    /// Other countries. No constant of the model was set by looking at them.
    pub const ABROAD: [History; 4] = [
        History::Britain,
        History::Germany,
        History::Japan,
        History::Russia,
    ];

    /// The past periods and the projection.
    pub const EVERY: [History; 9] = [
        History::Gilded,
        History::Depression,
        History::Postwar,
        History::Recent,
        History::Today,
        History::Britain,
        History::Germany,
        History::Japan,
        History::Russia,
    ];

    pub fn name(self) -> &'static str {
        match self {
            History::Gilded => "US 1870 to 1913, before the Fed",
            History::Depression => "US 1925 to 1945, Depression and war",
            History::Postwar => "US 1948 to 1999, postwar",
            History::Recent => "US 2000 to 2024, 2008 and COVID",
            History::Today => "US from 2025, with states and cities",
            History::Britain => "Britain 1920 to 1938, gold and slump",
            History::Germany => "Germany 1925 to 1938, slump and rearmament",
            History::Japan => "Japan 1985 to 2019, bubble and lost decades",
            History::Russia => "Russia 1989 to 2008, end of planning",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            History::Gilded => "gilded",
            History::Depression => "depression",
            History::Postwar => "postwar",
            History::Recent => "recent",
            History::Today => "today",
            History::Britain => "britain",
            History::Germany => "germany",
            History::Japan => "japan",
            History::Russia => "russia",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::EVERY.into_iter().find(|h| h.key() == key)
    }

    pub fn country(self) -> &'static str {
        match self {
            History::Britain => "United Kingdom",
            History::Germany => "Germany",
            History::Japan => "Japan",
            History::Russia => "Russia",
            _ => "United States",
        }
    }

    fn code(self) -> &'static str {
        match self {
            History::Britain => "GBR",
            History::Germany => "DEU",
            History::Japan => "JPN",
            History::Russia => "RUS",
            _ => "USA",
        }
    }

    pub fn span(self) -> (f64, f64) {
        match self {
            History::Gilded => (1870.0, 1914.0),
            History::Depression => (1925.0, 1946.0),
            History::Postwar => (1948.0, 2000.0),
            History::Recent => (2000.0, 2025.0),
            History::Today => (2025.0, 2060.0),
            History::Britain => (1920.0, 1939.0),
            History::Germany => (1925.0, 1939.0),
            History::Japan => (1985.0, 2020.0),
            History::Russia => (1989.0, 2009.0),
        }
    }

    fn csv(self) -> &'static str {
        match self {
            History::Gilded => include_str!("../../../data/us_1870.csv"),
            History::Depression => include_str!("../../../data/us_1929.csv"),
            History::Postwar => include_str!("../../../data/us_1946.csv"),
            History::Recent => include_str!("../../../data/us_2000.csv"),
            History::Today => include_str!("../../../data/us_forecasts.csv"),
            History::Britain => include_str!("../../../data/gb_1920.csv"),
            History::Germany => include_str!("../../../data/de_1925.csv"),
            History::Japan => include_str!("../../../data/jp_1985.csv"),
            History::Russia => include_str!("../../../data/ru_1989.csv"),
        }
    }

    /// The start whose people and capital are closest to this period.
    pub fn base(self) -> Start {
        match self {
            History::Gilded => Start::Industrial,
            History::Recent | History::Today | History::Japan => Start::AiEra,
            _ => Start::Modern,
        }
    }

    /// Technology known at the time. It stays fixed, and `trend` stands in for steady progress.
    pub fn tech(self) -> u64 {
        let with = |era: u8, more: &[T]| {
            more.iter()
                .fold(up_to_era(era), |b, &t| b | 1 << t as usize)
        };
        let without =
            |bits: u64, less: &[T]| less.iter().fold(bits, |b, &t| b & !(1 << t as usize));
        match self {
            History::Gilded => without(up_to_era(4), &[T::Electricity, T::Fertilizer]),
            History::Depression | History::Britain | History::Germany => {
                with(4, &[T::Combustion, T::MassProduction, T::Radio])
            }
            History::Postwar | History::Russia => with(
                4,
                &[
                    T::Combustion,
                    T::MassProduction,
                    T::Radio,
                    T::Antibiotics,
                    T::GreenRev,
                ],
            ),
            History::Recent | History::Japan => without(up_to_era(5), &[T::Renewables]),
            History::Today => with(5, &[T::MachineLearning]),
        }
    }

    /// Yearly growth of productivity that the data shows over the whole period.
    pub fn trend(self) -> f64 {
        match self {
            History::Gilded => 0.02,
            History::Depression => 0.03,
            History::Postwar => 0.023,
            History::Recent | History::Today => 0.013,
            History::Britain => 0.018,
            History::Germany => 0.025,
            History::Japan => 0.013,
            History::Russia => 0.006,
        }
    }

    /// Public debt at the start, as a share of GDP.
    pub fn debt(self) -> f64 {
        match self {
            History::Gilded => 0.25,
            History::Depression => 0.22,
            History::Postwar => 0.92,
            History::Recent => 0.333,
            History::Today => 0.99,
            History::Britain => 1.256,
            History::Germany => 0.2,
            History::Japan => 0.68,
            History::Russia => 0.2,
        }
    }

    /// Yearly values of a series for the country of this period.
    pub fn data(self, series: &str) -> Vec<(f64, f64)> {
        // For the years ahead, forecasts of the Congressional Budget Office stand in for the record.
        let series = match (self, series) {
            (History::Today, "debt_to_gdp") => "cbo_debt_held_by_public_to_gdp",
            (History::Today, "cpi_inflation") => "cbo_cpi_inflation",
            (History::Today, "unemployment") => "cbo_unemployment_rate",
            _ => series,
        };
        self.csv()
            .lines()
            .filter_map(|l| {
                let mut f = l.splitn(5, ',');
                if f.next()? != series || f.next()? != self.code() {
                    return None;
                }
                Some((f.next()?.parse().ok()?, f.next()?.parse().ok()?))
            })
            .collect()
    }

    /// What the government did and what hit the country, by date.
    pub fn script(self) -> &'static [(f64, Choice)] {
        static ALL: [OnceLock<Vec<(f64, Choice)>>; 9] = [const { OnceLock::new() }; 9];
        ALL[self as usize].get_or_init(|| self.write_script())
    }

    fn write_script(self) -> Vec<(f64, Choice)> {
        let (from, _) = self.span();
        let mut out: Vec<(f64, Choice)> = Vec::new();
        {
            let mut p = |year: f64, policy: P, value: f64| {
                out.push((
                    year,
                    Choice::Policy {
                        nation: 0,
                        policy,
                        value: Some(value),
                    },
                ))
            };
            // Deficits follow the federal accounts.
            let (spent, raised) = (self.data("spending_to_gdp"), self.data("revenue_to_gdp"));
            for (year, s) in &spent {
                if let Some((_, r)) = raised.iter().find(|x| x.0 == *year) {
                    p(*year, P::Deficit, s - r);
                }
            }
            for (year, d) in self.data("deficit_to_gdp") {
                p(year, P::Deficit, d);
            }
            for (year, x) in self.data("private_sector_share") {
                p(year, P::StateOwnership, 1.0 - x);
            }
            for (year, d) in self.data("defense_to_gdp") {
                p(year, P::Military, d);
            }
            match self {
                History::Gilded => {
                    for (k, v) in [
                        (P::GoldStandard, 1.0),
                        (P::CentralBank, 0.0),
                        (P::DepositInsurance, 0.0),
                        (P::Bailouts, 0.0),
                        (P::Regulation, 0.02),
                        (P::Unions, 0.03),
                        (P::Military, 0.007),
                        (P::Infrastructure, 0.012),
                        (P::Education, 0.012),
                        (P::Health, 0.003),
                        (P::Stimulus, 0.0),
                        (P::Unemployment, 0.0),
                        (P::MinWage, 0.0),
                        (P::Tariff, 0.4),
                        (P::BankCapital, 0.2),
                        (P::WorkWeek, 60.0),
                    ] {
                        p(from, k, v);
                    }
                }
                History::Depression => {
                    for (k, v) in [
                        (P::GoldStandard, 1.0),
                        (P::CentralBank, 0.3),
                        (P::DepositInsurance, 0.0),
                        (P::Bailouts, 0.0),
                        (P::Regulation, 0.08),
                        (P::Unions, 0.1),
                        (P::Infrastructure, 0.03),
                        (P::Education, 0.03),
                        (P::Health, 0.01),
                        (P::Stimulus, 0.0),
                        (P::Unemployment, 0.0),
                        (P::MinWage, 0.0),
                        (P::Checks, 0.0),
                        (P::Qe, 0.0),
                        (P::Tariff, 0.14),
                        (P::BankCapital, 0.13),
                        (P::WorkWeek, 48.0),
                        (P::Military, 0.01),
                    ] {
                        p(from, k, v);
                    }
                    p(1930.5, P::Tariff, 0.20);
                    // Reconstruction Finance Corporation, then the bank holiday and deposit insurance.
                    p(1932.1, P::Bailouts, 0.15);
                    p(1933.2, P::Bailouts, 0.6);
                    p(1933.2, P::DepositInsurance, 0.6);
                    p(1934.0, P::DepositInsurance, 0.95);
                    p(1933.3, P::GoldStandard, 0.3);
                    p(1933.3, P::CentralBank, 0.5);
                    p(1933.5, P::Regulation, 0.25);
                    p(1933.5, P::Unions, 0.25);
                    p(1935.5, P::Unions, 0.45);
                    p(1933.4, P::Stimulus, 0.03);
                    p(1935.4, P::Stimulus, 0.04);
                    p(1937.0, P::Stimulus, 0.02);
                    p(1938.4, P::Stimulus, 0.035);
                    p(1941.0, P::Stimulus, 0.01);
                    p(1938.0, P::Unemployment, 0.15);
                    p(1938.8, P::MinWage, 0.25);
                    p(1934.6, P::Tariff, 0.16);
                    p(1938.8, P::WorkWeek, 42.0);
                    p(1942.0, P::WorkWeek, 46.0);
                    p(1942.3, P::PriceControls, 0.8);
                }
                History::Postwar => {
                    for (k, v) in [
                        (P::GoldStandard, 0.35),
                        (P::CentralBank, 0.7),
                        (P::InflationTarget, 0.02),
                        (P::DepositInsurance, 0.95),
                        (P::Bailouts, 0.4),
                        (P::Regulation, 0.45),
                        (P::Unions, 0.55),
                        (P::Infrastructure, 0.03),
                        (P::Education, 0.04),
                        (P::Health, 0.02),
                        (P::Unemployment, 0.2),
                        (P::MinWage, 0.3),
                        (P::Checks, 0.0),
                        (P::Stimulus, 0.0),
                        (P::Military, 0.06),
                        (P::BankCapital, 0.08),
                        (P::WorkWeek, 40.0),
                        (P::Tariff, 0.07),
                    ] {
                        p(from, k, v);
                    }
                    p(1950.6, P::Military, 0.13);
                    p(1954.0, P::Military, 0.10);
                    p(1966.0, P::Military, 0.085);
                    p(1970.0, P::Military, 0.065);
                    p(1976.0, P::Military, 0.05);
                    p(1983.0, P::Military, 0.06);
                    p(1992.0, P::Military, 0.04);
                    p(1966.0, P::Health, 0.035);
                    p(1980.0, P::Health, 0.05);
                    p(1995.0, P::Health, 0.06);
                    // A central bank that tolerated more inflation, until Volcker.
                    p(1966.0, P::InflationTarget, 0.045);
                    p(1972.0, P::InflationTarget, 0.07);
                    p(1974.0, P::InflationTarget, 0.085);
                    p(1951.2, P::CentralBank, 1.0);
                    // Studies find that before 1979 rates rose by less than inflation did.
                    p(1965.9, P::FedPressure, 1.0);
                    p(1979.8, P::FedPressure, 0.0);
                    p(1979.8, P::InflationTarget, 0.06);
                    p(1981.5, P::InflationTarget, 0.04);
                    p(1984.0, P::InflationTarget, 0.03);
                    p(1994.0, P::InflationTarget, 0.022);
                    p(1971.6, P::GoldStandard, 0.0);
                    p(1971.6, P::PriceControls, 0.4);
                    p(1974.3, P::PriceControls, 0.0);
                    p(1981.0, P::Regulation, 0.35);
                    p(1981.6, P::Unions, 0.3);
                    p(1995.0, P::Unions, 0.2);
                    p(1981.0, P::MinWage, 0.25);
                }
                History::Recent => {
                    for (k, v) in [
                        (P::GoldStandard, 0.0),
                        (P::CentralBank, 1.0),
                        (P::InflationTarget, 0.02),
                        (P::DepositInsurance, 0.95),
                        (P::Bailouts, 0.5),
                        (P::Regulation, 0.3),
                        (P::Unions, 0.18),
                        (P::Infrastructure, 0.03),
                        (P::Education, 0.05),
                        (P::Health, 0.07),
                        (P::Unemployment, 0.25),
                        (P::MinWage, 0.2),
                        (P::Checks, 0.0),
                        (P::Stimulus, 0.0),
                        (P::Military, 0.035),
                        (P::BankCapital, 0.06),
                        (P::WorkWeek, 40.0),
                        (P::Tariff, 0.015),
                        (P::Qe, 0.0),
                    ] {
                        p(from, k, v);
                    }
                    p(2003.0, P::Regulation, 0.15);
                    p(2008.75, P::Bailouts, 0.9);
                    p(2009.1, P::Stimulus, 0.02);
                    p(2011.0, P::Stimulus, 0.0);
                    p(2008.9, P::Qe, 0.04);
                    p(2014.8, P::Qe, 0.0);
                    p(2010.6, P::Regulation, 0.35);
                    p(2010.6, P::BankCapital, 0.10);
                    p(2010.0, P::Health, 0.08);
                    p(2018.5, P::Tariff, 0.03);
                    // CARES Act and the relief laws that followed.
                    p(2020.2, P::Qe, 0.10);
                    p(2020.25, P::Checks, 0.05);
                    p(2020.25, P::Unemployment, 0.6);
                    p(2020.8, P::Checks, 0.02);
                    p(2021.2, P::Checks, 0.06);
                    p(2021.7, P::Checks, 0.0);
                    p(2021.7, P::Unemployment, 0.25);
                    p(2022.2, P::Qe, 0.0);
                }
                History::Today => {
                    for &(k, v) in NOW {
                        p(from, k, v);
                    }
                    for r in RULES {
                        p(from, r.p, r.now);
                    }
                    for (k, v) in [
                        (P::GoldStandard, 0.0),
                        (P::CentralBank, 1.0),
                        (P::InflationTarget, 0.02),
                        (P::DepositInsurance, 0.95),
                        (P::Bailouts, 0.8),
                        (P::Regulation, 0.35),
                        (P::Unions, 0.1),
                        (P::Infrastructure, 0.028),
                        (P::Education, 0.052),
                        (P::Health, 0.055),
                        (P::Unemployment, 0.25),
                        (P::MinWage, 0.2),
                        (P::Checks, 0.0),
                        (P::Stimulus, 0.0),
                        (P::Military, 0.031),
                        (P::BankCapital, 0.10),
                        (P::WorkWeek, 40.0),
                        (P::Qe, 0.0),
                        (P::Ubi, 0.0),
                        (P::WageSubsidy, 0.0),
                        (P::JobGuarantee, 0.0),
                        (P::AutomationTax, 0.0),
                        (P::ComputeTax, 0.0),
                        (P::WealthFund, 0.0),
                        (P::WealthTax, 0.0),
                        (P::CarbonTax, 0.0),
                        (P::GreenSubsidy, 0.001),
                        (P::MoneyFinance, 0.0),
                        (P::Immigration, 0.0),
                        // Collected rates, after the court rulings of 2026.
                        (P::Tariff, 0.078),
                        // Only sets how high taxes are when the projection begins.
                        (P::Deficit, 0.058),
                    ] {
                        p(from, k, v);
                    }
                    // Spending that budgets do not index shrinks next to the economy.
                    for k in 1..=11 {
                        p(from + k as f64, P::Military, 0.031 - 0.0005 * k as f64);
                    }
                    p(2028.0, P::Health, 0.052);
                    p(2026.5, P::Tariff, 0.067);
                    p(2027.0, P::Tariff, 0.08);
                    p(2026.0, P::Migrants, -0.0005);
                    p(2027.0, P::Migrants, -0.0014);
                    p(2029.0, P::Migrants, 0.0015);
                    p(2031.0, P::Migrants, 0.0034);
                }
                History::Britain => {
                    for (k, v) in [
                        (P::GoldStandard, 0.3),
                        (P::CentralBank, 0.6),
                        (P::InflationTarget, 0.0),
                        (P::DepositInsurance, 0.0),
                        (P::Bailouts, 0.5),
                        (P::Regulation, 0.12),
                        (P::Unions, 0.45),
                        (P::Infrastructure, 0.03),
                        (P::Education, 0.025),
                        (P::Health, 0.012),
                        (P::Stimulus, 0.0),
                        (P::Unemployment, 0.35),
                        (P::MinWage, 0.1),
                        (P::Checks, 0.0),
                        (P::Qe, 0.0),
                        (P::Tariff, 0.05),
                        (P::BankCapital, 0.1),
                        (P::WorkWeek, 47.0),
                        (P::Military, 0.04),
                    ] {
                        p(from, k, v);
                    }
                    p(1922.0, P::Military, 0.028);
                    p(1924.0, P::Military, 0.025);
                    // Back to gold at the old parity, and off it in the crisis of 1931.
                    p(1925.3, P::GoldStandard, 1.0);
                    p(1931.7, P::GoldStandard, 0.2);
                    p(1931.7, P::InflationTarget, 0.015);
                    p(1926.9, P::Unions, 0.35);
                    p(1932.2, P::Tariff, 0.13);
                    p(1936.0, P::Military, 0.04);
                    p(1937.0, P::Military, 0.055);
                    p(1938.0, P::Military, 0.075);
                }
                History::Germany => {
                    for (k, v) in [
                        (P::GoldStandard, 1.0),
                        (P::CentralBank, 0.5),
                        (P::DepositInsurance, 0.0),
                        (P::Bailouts, 0.3),
                        (P::Regulation, 0.15),
                        (P::Unions, 0.5),
                        (P::Infrastructure, 0.03),
                        (P::Education, 0.035),
                        (P::Health, 0.02),
                        (P::Stimulus, 0.0),
                        (P::Unemployment, 0.3),
                        (P::MinWage, 0.2),
                        (P::Checks, 0.0),
                        (P::Qe, 0.0),
                        (P::Tariff, 0.1),
                        (P::BankCapital, 0.1),
                        (P::WorkWeek, 48.0),
                        (P::Military, 0.01),
                        (P::Deficit, 0.01),
                    ] {
                        p(from, k, v);
                    }
                    // The cabinet of 1930 to 1932 cut spending to hold on to gold.
                    p(1930.3, P::Deficit, 0.0);
                    p(1930.6, P::Unemployment, 0.2);
                    p(1931.6, P::GoldStandard, 0.3);
                    p(1931.6, P::Bailouts, 0.8);
                    p(1932.0, P::Tariff, 0.2);
                    // Work programs, the end of free unions, then arms paid for with debt.
                    p(1933.4, P::Unions, 0.0);
                    p(1933.5, P::Stimulus, 0.03);
                    p(1933.5, P::Deficit, 0.03);
                    p(1934.0, P::Military, 0.04);
                    p(1935.0, P::Military, 0.07);
                    p(1935.0, P::Deficit, 0.05);
                    p(1935.0, P::Stimulus, 0.01);
                    p(1936.0, P::Military, 0.10);
                    p(1937.0, P::Military, 0.13);
                    p(1938.0, P::Military, 0.18);
                    p(1938.0, P::Deficit, 0.09);
                    p(1936.8, P::PriceControls, 0.7);
                }
                History::Japan => {
                    for (k, v) in [
                        (P::GoldStandard, 0.0),
                        (P::CentralBank, 1.0),
                        (P::InflationTarget, 0.01),
                        (P::DepositInsurance, 0.95),
                        (P::Bailouts, 0.6),
                        (P::Regulation, 0.3),
                        (P::Unions, 0.25),
                        (P::Infrastructure, 0.05),
                        (P::Education, 0.04),
                        (P::Health, 0.05),
                        (P::Unemployment, 0.15),
                        (P::MinWage, 0.2),
                        (P::Checks, 0.0),
                        (P::Stimulus, 0.0),
                        (P::Military, 0.01),
                        (P::BankCapital, 0.06),
                        (P::WorkWeek, 42.0),
                        (P::Tariff, 0.03),
                        (P::Qe, 0.0),
                    ] {
                        p(from, k, v);
                    }
                    p(1992.7, P::Stimulus, 0.015);
                    p(2002.0, P::Stimulus, 0.0);
                    p(1994.0, P::WorkWeek, 40.0);
                    p(2000.0, P::Health, 0.06);
                    p(2009.0, P::Health, 0.08);
                    p(2009.2, P::Stimulus, 0.015);
                    p(2011.0, P::Stimulus, 0.0);
                    p(1998.8, P::Bailouts, 0.9);
                    // Bond buying from 2001 to 2006, and on a far larger scale from 2013.
                    p(2001.2, P::Qe, 0.03);
                    p(2006.2, P::Qe, 0.0);
                    p(2013.3, P::Qe, 0.12);
                    p(2016.7, P::Qe, 0.06);
                    p(2013.1, P::InflationTarget, 0.02);
                }
                History::Russia => {
                    for (k, v) in [
                        (P::GoldStandard, 0.0),
                        (P::CentralBank, 0.1),
                        (P::DepositInsurance, 0.9),
                        (P::Bailouts, 0.9),
                        (P::Regulation, 0.8),
                        (P::Unions, 0.1),
                        (P::Infrastructure, 0.04),
                        (P::Education, 0.045),
                        (P::Health, 0.03),
                        (P::Unemployment, 0.0),
                        (P::MinWage, 0.2),
                        (P::Checks, 0.0),
                        (P::Stimulus, 0.0),
                        (P::Military, 0.12),
                        (P::BankCapital, 0.06),
                        (P::WorkWeek, 41.0),
                        (P::Tariff, 0.1),
                        (P::Qe, 0.0),
                        (P::PriceControls, 0.9),
                        (P::Deficit, 0.08),
                        (P::MoneyFinance, 1.0),
                    ] {
                        p(from, k, v);
                    }
                    p(1991.0, P::Deficit, 0.15);
                    p(1992.0, P::PriceControls, 0.1);
                    p(1992.0, P::Military, 0.05);
                    p(1992.0, P::Regulation, 0.3);
                    p(1992.0, P::Unemployment, 0.1);
                    p(1993.0, P::Deficit, 0.10);
                    p(1995.3, P::MoneyFinance, 0.1);
                    p(1995.3, P::CentralBank, 0.5);
                    p(1995.3, P::InflationTarget, 0.1);
                    p(1996.0, P::Deficit, 0.08);
                    p(1999.0, P::Deficit, 0.0);
                    p(2000.0, P::Deficit, -0.03);
                }
            }
        }
        use ShockKind::*;
        let shocks: &[(f64, ShockKind, f64, f64)] = match self {
            History::Gilded => &[
                (1873.7, Confidence, 0.45, 3.0),
                (1873.7, BankLosses, 0.08, 2.0),
                (1884.4, Confidence, 0.2, 1.0),
                (1893.3, Confidence, 0.5, 3.0),
                (1893.3, BankLosses, 0.10, 2.0),
                (1907.8, Confidence, 0.5, 1.0),
                (1907.8, BankLosses, 0.06, 1.0),
            ],
            History::Depression => &[
                (1928.2, TightMoney, 0.02, 1.5),
                (1929.8, Confidence, 0.45, 3.5),
                (1930.8, BankLosses, 0.09, 1.0),
                (1931.7, BankLosses, 0.13, 1.5),
                (1931.75, TightMoney, 0.05, 1.5),
                (1937.0, TightMoney, 0.06, 1.0),
                (1937.4, Confidence, 0.25, 1.0),
            ],
            History::Postwar => &[
                (1957.6, Confidence, 0.12, 1.0),
                // Oil cost 2.5 times as much in 1974, stayed there, and doubled again by 1980.
                (1973.8, Energy, 0.9, 11.0),
                // The Federal Reserve raised rates to 13% in 1974 and to 19% in 1981.
                (1973.4, TightMoney, 0.05, 1.5),
                (1974.0, Confidence, 0.15, 1.5),
                (1980.8, TightMoney, 0.16, 2.2),
                (1979.2, Energy, 1.4, 7.0),
                (1987.8, Confidence, 0.08, 0.5),
                (1990.6, Energy, 0.3, 1.0),
                (1990.6, Confidence, 0.12, 1.0),
            ],
            History::Recent => &[
                // Easy lending: subprime went from about 8% to 20% of new mortgages.
                (2001.9, Housing, -0.2, 4.7),
                (2001.2, Confidence, 0.1, 1.5),
                (2006.6, Housing, 0.08, 3.0),
                (2008.2, Energy, 0.3, 0.8),
                (2008.0, BankLosses, 0.045, 2.0),
                (2008.7, Confidence, 0.12, 4.0),
                (2020.2, Pandemic, 0.18, 1.3),
                (2021.3, Energy, 0.5, 1.8),
            ],
            // The closure of the Strait of Hormuz.
            History::Today => &[(2026.2, Energy, 0.35, 1.2)],
            History::Britain => &[
                // Bank Rate of 7% ended the boom after the war.
                (1920.3, TightMoney, 0.10, 1.8),
                (1920.8, Confidence, 0.25, 1.5),
                (1925.3, TightMoney, 0.03, 2.0),
                // The coal and general strikes.
                (1926.3, Output, 0.05, 0.6),
                (1929.9, Confidence, 0.25, 2.5),
                (1931.6, Confidence, 0.1, 1.0),
            ],
            History::Germany => &[
                (1925.8, Confidence, 0.2, 0.8),
                // Foreign loans stop, then flee.
                (1929.0, TightMoney, 0.03, 2.0),
                (1930.7, Confidence, 0.4, 3.0),
                (1931.5, BankLosses, 0.12, 1.5),
                (1931.5, TightMoney, 0.05, 1.0),
            ],
            History::Japan => &[
                // Easy lending against land, then a long fall in its price.
                (1986.0, Housing, -0.2, 4.5),
                (1989.6, TightMoney, 0.08, 1.8),
                (1990.1, Confidence, 0.15, 2.0),
                (1991.0, Housing, 0.08, 13.0),
                (1992.5, BankLosses, 0.03, 4.0),
                (1997.8, BankLosses, 0.07, 2.5),
                (1997.8, Confidence, 0.15, 1.5),
                (2008.7, Confidence, 0.3, 1.5),
                (2011.2, Output, 0.02, 1.0),
            ],
            // Supply chains between the republics broke and trade with the old allies ended.
            History::Russia => &[
                (1990.5, Output, 0.25, 9.0),
                (1992.0, Confidence, 0.2, 4.0),
                (1998.6, Confidence, 0.3, 1.0),
                (1998.6, BankLosses, 0.12, 1.0),
            ],
        };
        for &(year, kind, size, years) in shocks {
            let shock = Shock {
                kind,
                size,
                years,
                age: 0.0,
            };
            out.push((year, Choice::Shock { nation: 0, shock }));
        }
        out.sort_by(|a, b| a.0.total_cmp(&b.0));
        out
    }

    /// Compares a branch with the record, one entry per series that both have.
    pub fn compare(self, branch: &Branch) -> Vec<Score> {
        let mean = |stat: S, year: f64| -> Option<f64> {
            let (mut sum, mut n) = (0.0, 0.0);
            let from = branch.rows.partition_point(|r| r.year < year + 1e-6);
            for r in &branch.rows[from..] {
                if r.year > year + 1.0 + 1e-6 {
                    break;
                }
                sum += Timeline::value(r, Some(0), stat)?;
                n += 1.0;
            }
            let full = branch
                .rows
                .last()
                .is_some_and(|r| r.year >= year + 1.0 - 1e-6);
            (n > 0.0 && full).then(|| sum / n)
        };
        // The replay of 2000 to 2024 starts from the debt that private lenders held. The gross
        // figure also counts what the state owes itself.
        let skip = |series: &str| self == History::Recent && series == "debt_to_gdp";
        MATCHES
            .iter()
            .filter(|m| !skip(m.series))
            .filter_map(|m| {
                let mut points: Vec<(f64, f64, f64)> = self
                    .data(m.series)
                    .into_iter()
                    .filter_map(|(year, real)| Some((year, real, mean(m.stat, year)?)))
                    .collect();
                let first = *points.first()?;
                if m.scale == Scale::Index {
                    for p in &mut points {
                        p.1 *= 100.0 / first.1;
                        p.2 *= 100.0 / first.2;
                    }
                }
                let n = points.len() as f64;
                let error = (points.iter().map(|p| (p.1 - p.2).powi(2)).sum::<f64>() / n).sqrt();
                let moves: Vec<(f64, f64)> = points
                    .windows(2)
                    .map(|w| (w[1].1 - w[0].1, w[1].2 - w[0].2))
                    .collect();
                Some(Score {
                    series: m.series,
                    stat: m.stat,
                    scale: m.scale,
                    points,
                    error,
                    moves: correlation(&moves),
                })
            })
            .collect()
    }
}

fn correlation(v: &[(f64, f64)]) -> f64 {
    let n = v.len().max(1) as f64;
    let a = v.iter().map(|x| x.0).sum::<f64>() / n;
    let b = v.iter().map(|x| x.1).sum::<f64>() / n;
    let (mut ab, mut aa, mut bb) = (0.0, 0.0, 0.0);
    for (x, y) in v {
        ab += (x - a) * (y - b);
        aa += (x - a).powi(2);
        bb += (y - b).powi(2);
    }
    ab / (aa * bb).sqrt().max(1e-12)
}
