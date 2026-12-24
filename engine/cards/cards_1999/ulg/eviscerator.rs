// Generated from the card store by `just card header`: notes go below the end marker.
//! Eviscerator {3}{B}{B}
//! Creature — Phyrexian Horror, 5/5
//!
//! Protection from white
//! When this creature enters, you lose 5 life.
// End of the generated card header.
// Provisional (unread ec1375415dff, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Eviscerator
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::WHITE,
            ))],
        }),
        when_enters(&lose_life(you(), 5)),
    ])
    .card();
