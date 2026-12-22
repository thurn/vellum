// Generated from the card store by `just card header`: notes go below the end marker.
//! Loxodon Anchorite {2}{W}{W}
//! Creature — Elephant Cleric, 2/3
//!
//! {T}: Prevent the next 2 damage that would be dealt to any target this turn.
// End of the generated card header.
// Phase draft 8c4292262df8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::LoxodonAnchorite
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::any_target())
        .effect(&prevent_next_damage(Recipients::target(SpecIx::new(0)), 2))])
    .card();
