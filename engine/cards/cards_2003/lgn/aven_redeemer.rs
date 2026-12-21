// Generated from the card store by `just card header`: notes go below the end marker.
//! Aven Redeemer {3}{W}
//! Creature — Bird Cleric, 2/2
//!
//! Flying
//! {T}: Prevent the next 2 damage that would be dealt to any target this turn.
// End of the generated card header.
// Phase draft 9e6c60e90322: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::AvenRedeemer
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::any_target())
        .effect(&prevent_next_damage(Recipients::target(SpecIx::new(0)), 2))])
    .card();
