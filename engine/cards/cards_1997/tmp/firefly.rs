// Generated from the card store by `just card header`: notes go below the end marker.
//! Firefly {3}{R}
//! Creature — Insect, 1/1
//!
//! Flying
//! {R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 383333dc2a5f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Firefly
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
