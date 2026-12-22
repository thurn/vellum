// Generated from the card store by `just card header`: notes go below the end marker.
//! Kithkin Healer {2}{W}
//! Creature — Kithkin Cleric, 2/2
//!
//! {T}: Prevent the next 1 damage that would be dealt to any target this turn.
// End of the generated card header.
// Phase draft edc693d83cdd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::KithkinHealer
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::any_target())
        .effect(&prevent_next_damage(Recipients::target(SpecIx::new(0)), 1))])
    .card();
