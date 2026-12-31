// Generated from the card store by `just card header`: notes go below the end marker.
//! Roterothopter {1}
//! Artifact Creature — Thopter, 0/2
//!
//! Flying
//! {2}: This creature gets +1/+0 until end of turn. Activate no more than twice each turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Roterothopter
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{2}")))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))
        .activate_twice_each_turn()])
    .card();
