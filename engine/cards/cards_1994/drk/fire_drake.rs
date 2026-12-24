// Generated from the card store by `just card header`: notes go below the end marker.
//! Fire Drake {1}{R}{R}
//! Creature — Drake, 1/2
//!
//! Flying
//! {R}: This creature gets +1/+0 until end of turn. Activate only once each turn.
// End of the generated card header.
// Provisional (unread bae7a679881f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FireDrake
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{R}")))
        .once_each_turn()
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
