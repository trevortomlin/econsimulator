//! Economic history simulator.
//!
//! Households are grouped by region and occupation, firms and banks are individual, and nations
//! trade, fight and govern on a generated hex world. The model is deterministic: the same
//! [`Config`] and decisions always give the same history.

// Goods, classes and regions index several arrays at once, so counters read better than zips.
#![allow(clippy::needless_range_loop)]

pub mod america;
pub mod credit;
pub mod economy;
pub mod empire;
pub mod experiments;
pub mod fast;
pub mod future;
pub mod guess;
pub mod history;
pub mod local;
pub mod map;
pub mod policy;
pub mod relations;
pub mod rng;
pub mod rules;
pub mod scenarios;
pub mod society;
pub mod stats;
pub mod tech;
pub mod timeline;
pub mod turmoil;
pub mod types;
pub mod world;

pub use timeline::{Choice, Timeline};
pub use types::*;
pub use world::{Config, Start};

/// CO2 rise in ppm per unit of fossil energy.
pub(crate) const PPM_PER_ENERGY: f64 = 3.0e-9;
