// Generated from the card store by `just card header`: notes go below the end marker.
//! Talonrend {4}{U}
//! Creature — Elemental, 0/5
//!
//! Flying
//! {U/R}: This creature gets +1/-1 until end of turn.
// End of the generated card header.
// Provisional (unread e59478f71256, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Talonrend
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{U/R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, -1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
