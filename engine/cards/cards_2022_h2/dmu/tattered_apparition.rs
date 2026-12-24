// Generated from the card store by `just card header`: notes go below the end marker.
//! Tattered Apparition {3}{B}
//! Creature — Shade, 2/2
//!
//! Flying
//! {1}{B}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread bb88901b2ae4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TatteredApparition
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
