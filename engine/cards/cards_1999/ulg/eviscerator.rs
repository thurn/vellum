// Generated from the card store by `just card header`: notes go below the end marker.
//! Eviscerator {3}{B}{B}
//! Creature — Phyrexian Horror, 5/5
//!
//! Protection from white
//! When this creature enters, you lose 5 life.
// End of the generated card header.
// Phase draft ec1375415dff: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
