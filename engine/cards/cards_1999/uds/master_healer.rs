// Generated from the card store by `just card header`: notes go below the end marker.
//! Master Healer {4}{W}
//! Creature — Human Cleric, 1/4
//!
//! {T}: Prevent the next 4 damage that would be dealt to any target this turn.
// End of the generated card header.
// Phase draft df1d7da17470: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::MasterHealer
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::any_target())
        .effect(&prevent_next_damage(Recipients::target(SpecIx::new(0)), 4))])
    .card();
