// Generated from the card store by `just card header`: notes go below the end marker.
//! Paradise Plume {4}
//! Artifact
//!
//! As this artifact enters, choose a color.
//! Whenever a player casts a spell of the chosen color, you may gain 1 life.
//! {T}: Add one mana of the chosen color.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ParadisePlume
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        Ability::triggered(&Trigger::casts(
            Players::EachPlayer,
            Filter::Chosen(ChosenKind::Color),
        ))
        .effect(&may(you(), &gain_life(you(), 1))),
        Ability::mana_of(Cost::TAP, &[Term::chosen_color()]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
