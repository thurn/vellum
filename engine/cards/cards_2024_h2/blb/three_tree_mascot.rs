// Generated from the card store by `just card header`: notes go below the end marker.
//! Three Tree Mascot {2}
//! Artifact Creature — Shapeshifter, 2/1
//!
//! Changeling (This card is every creature type.)
//! {1}: Add one mana of any color. Activate only once each turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThreeTreeMascot
    .keywords(Keywords::CHANGELING)
    .abilities(&[
        Ability::mana(Cost::mana(mana("{1}")), ManaSet::any_color(1)).once_each_turn(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
