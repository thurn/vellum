// Generated from the card store by `just card header`: notes go below the end marker.
//! True-Name Nemesis {1}{U}{U}
//! Creature — Merfolk Rogue, 3/1
//!
//! As this creature enters, choose a player.
//! This creature has protection from the chosen player.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrueNameNemesis
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Player)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::AddProtection(Protection::CHOSEN_PLAYER)],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
