//! Parts of the United States that need real detail: states, politics, people, health care and
//! trading partners. All of it starts neutral in 2025, like the rules in [`crate::local`].

pub mod health;
pub mod partners;
pub mod people;
pub mod politics;
pub mod states;

pub use health::Health;
pub use partners::Partners;
pub use people::Cohorts;
pub use politics::Politics;
pub use states::States;
