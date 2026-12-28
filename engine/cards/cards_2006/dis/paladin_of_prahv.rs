// Generated from the card store by `just card header`: notes go below the end marker.
//! Paladin of Prahv {4}{W}{W}
//! Creature — Human Knight, 3/4
//!
//! Whenever this creature deals damage, you gain that much life.
//! Forecast — {1}{W}, Reveal this card from your hand: Whenever target creature deals damage this
//! turn, you gain that much life. (Activate only during your upkeep and only once each turn.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PaladinOfPrahv
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_DAMAGE).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Carried,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
