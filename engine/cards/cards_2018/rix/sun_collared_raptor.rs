// Generated from the card store by `just card header`: notes go below the end marker.
//! Sun-Collared Raptor {1}{R}
//! Creature — Dinosaur, 1/2
//!
//! Trample
//! {2}{R}: This creature gets +3/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 37425c464082, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunCollaredRaptor
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(3, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
