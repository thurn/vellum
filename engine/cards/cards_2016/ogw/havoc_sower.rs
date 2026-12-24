// Generated from the card store by `just card header`: notes go below the end marker.
//! Havoc Sower {3}{B}
//! Creature — Eldrazi Drone, 3/3
//!
//! Devoid (This card has no color.)
//! {1}{C}: This creature gets +2/+1 until end of turn. ({C} represents colorless mana.)
// End of the generated card header.
// Provisional (unread 09149fb84fe3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HavocSower
    .keywords(Keywords::DEVOID)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{C}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
