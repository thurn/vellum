// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightning Wolf {3}{R}
//! Creature — Wolf, 4/3
//!
//! {1}{R}: This creature gains first strike until end of turn. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread bc1292f0abf8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LightningWolf
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{R}")))
        .as_a_sorcery()
        .effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        ))])
    .card();
