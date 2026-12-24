// Generated from the card store by `just card header`: notes go below the end marker.
//! Burrog Banemaker {B}
//! Creature — Frog Warlock, 1/1
//!
//! Deathtouch
//! {1}{B}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread baacd6adf7c6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurrogBanemaker
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
