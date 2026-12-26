// Generated from the card store by `just card header`: notes go below the end marker.
//! Rainbow Crow {3}{U}
//! Creature — Bird, 2/2
//!
//! Flying
//! {1}: This creature becomes the color of your choice until end of turn.
// End of the generated card header.
// Provisional (unread 3f4234362a7b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RainbowCrow
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
            this(),
            &[Modification::Chosen {
                kind: ChosenKind::Color,
                set: true,
            }],
            Duration::EndOfTurn,
        ))],
    )
    .card();
