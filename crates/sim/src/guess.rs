//! Strengths that no source pins down. They sit in one table so that experiments can vary all of
//! them at once and show which results depend on them.

use serde::{Deserialize, Serialize};

macro_rules! guesses {
    ($($id:ident, $value:expr, $name:expr;)*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        #[repr(usize)]
        pub enum G { $($id),* }
        impl G {
            pub const ALL: &[G] = &[$(G::$id),*];
            /// The value the model normally uses.
            pub fn usual(self) -> f64 { [$($value),*][self as usize] }
            pub fn name(self) -> &'static str { [$($name),*][self as usize] }
        }
        const COUNT: usize = [$(G::$id),*].len();
    };
}

guesses! {
    // Fitted by computer search to United States history.
    Dear, 0.029, "Spending put off when borrowing is dear";
    Wary, 0.109, "Spending put off after a banking crisis";
    Fear, 0.033, "Spending put off when confidence is low";
    Forget, 0.132, "How fast people forget a banking crisis";
    ScarIn, 0.95, "How fast long joblessness makes people hard to hire";
    ScarOut, 0.37, "How fast they find their way back";
    ScarBoom, 5.3, "How much faster they do in a boom";
    ScarFrom, 0.07, "Joblessness at which this starts";
    WaryFirms, 0.12, "Investment lost after a banking crisis";
    DearFirms, 0.0107, "Investment lost when borrowing is dear";
    EnergyPass, 2.5, "Energy costs passed on at once";
    PayChase, 0.385, "Pay that chases prices where unions are strong";
    Tolerance, 0.8, "Money printed when a central bank gives in to politics";
    MoneyGap, 0.547, "Money held back when inflation is high";
    MoneySlack, 0.286, "Money added in a slump";
    LetThrough, 20.0, "New bank money a central bank lets through in a slump";
    Hoard, 1.036, "Cash held back when confidence is low";
    JobFear, 0.174, "Confidence lost when joblessness rises";
    // Judgments about whole societies. Replays of history do not use them.
    TradeGain, 0.8, "Productivity gained from trade";
    Autocrat, 0.17, "Productivity lost under an autocracy";
    Rivalry, 0.2, "Research sped up by a rival of equal strength";
    Nationalism, 1.2, "Unrest of foreign peoples once they can read";
    Tribute, 0.12, "Income taken from a colony";
    ColonySchools, 0.6, "Schooling withheld from a colony";
    Bondage, 0.5, "Pay taken from enslaved workers";
    Cures, 0.7, "Medicine that reaches countries without the science";
    Lobby, 0.6, "Power of owners over laws that cost them";
    Strikes, 0.6, "Automation slowed by strikes";
    Minds, 0.25, "Ideas that come from more people";
}

/// Multipliers on every guess. 1 is the usual value.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Guesses([f32; COUNT]);

impl Default for Guesses {
    fn default() -> Self {
        Self([1.0; COUNT])
    }
}

impl Guesses {
    pub fn of(&self, g: G) -> f64 {
        g.usual() * self.0[g as usize] as f64
    }
    pub fn times(&self, g: G) -> f64 {
        self.0[g as usize] as f64
    }
    /// Sets how much larger than usual a guess is.
    pub fn set(&mut self, g: G, times: f64) {
        self.0[g as usize] = times as f32;
    }
}
