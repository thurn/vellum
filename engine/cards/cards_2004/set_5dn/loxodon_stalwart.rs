// Generated from the card store by `just card header`: notes go below the end marker.
//! Loxodon Stalwart {3}{W}{W}
//! Creature — Elephant Soldier, 3/3
//!
//! Vigilance
//! {W}: This creature gets +0/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 3a88cae57ae3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoxodonStalwart
    .keywords(Keywords::VIGILANCE)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{W}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(0, 1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
