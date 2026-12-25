// Generated from the card store by `just card header`: notes go below the end marker.
//! Moonlight Geist {2}{W}
//! Creature — Spirit, 2/1
//!
//! Flying
//! {3}{W}: Prevent all combat damage that would be dealt to and dealt by this creature this turn.
// End of the generated card header.
// Provisional (unread ad817922af58, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoonlightGeist
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}{W}"))).effect(&prevent_damage(
            Recipients::Permanents(this()),
            Prevention::All,
            None,
            PreventSide::ToAndBy,
            true,
        )),
    ])
    .card();
