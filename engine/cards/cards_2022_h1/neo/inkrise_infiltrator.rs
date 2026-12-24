// Generated from the card store by `just card header`: notes go below the end marker.
//! Inkrise Infiltrator {1}{B}
//! Creature — Human Ninja, 1/2
//!
//! Flying
//! {3}{B}: This creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread c5b9d3baa921, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InkriseInfiltrator
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
