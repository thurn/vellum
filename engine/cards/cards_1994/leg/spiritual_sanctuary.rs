// Generated from the card store by `just card header`: notes go below the end marker.
//! Spiritual Sanctuary {2}{W}{W}
//! Enchantment
//!
//! At the beginning of each player's upkeep, if that player controls a Plains, they gain 1 life.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEIR_PLAINS: Objects =
    permanents_controlled_by(&Players::ThatPlayer, Filter::Subtype(Subtype::Plains));

pub static CARD: CardDef = Printed::SpiritualSanctuary
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .only_if(&exists(&THEIR_PLAINS))
            .effect(&gain_life(that_player(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
