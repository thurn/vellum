// Generated from the card store by `just card header`: notes go below the end marker.
//! Squee, the Immortal {1}{R}{R}
//! Legendary Creature — Goblin, 2/1
//!
//! You may cast this card from your graveyard or from exile.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SqueeTheImmortal
    .casting(&[
        CastingOption::FromGraveyard {
            only_if: None,
            parts: &[],
            enters_with: None,
        },
        CastingOption::FromExile,
    ])
    .card();
