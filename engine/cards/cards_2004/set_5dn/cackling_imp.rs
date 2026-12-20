// Generated from the card store by `just card header`: notes go below the end marker.
//! Cackling Imp {2}{B}{B}
//! Creature — Imp, 2/2
//!
//! Flying
//! {T}: Target player loses 1 life.
// End of the generated card header.
// Phase draft 25c794676a53: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CacklingImp
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::player())
        .effect(&lose_life(target_player(), 1))])
    .card();
