// Generated from the card store by `just card header`: notes go below the end marker.
//! Pallimud {2}{R}
//! Creature — Beast, */3
//!
//! As this creature enters, choose an opponent.
//! Pallimud's power is equal to the number of tapped lands the chosen player controls.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CHOSEN_TAPPED_LANDS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Tapped,
    Filter::Whose(&Players::Chosen),
])));

pub static CARD: CardDef = Printed::Pallimud
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Opponent)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&CHOSEN_TAPPED_LANDS)],
        }),
    ])
    .card();
