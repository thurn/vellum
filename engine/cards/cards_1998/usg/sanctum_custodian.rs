// Generated from the card store by `just card header`: notes go below the end marker.
//! Sanctum Custodian {2}{W}
//! Creature — Human Cleric, 1/2
//!
//! {T}: Prevent the next 2 damage that would be dealt to any target this turn.
// End of the generated card header.
// Phase draft aeaac6238a98: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::SanctumCustodian
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::any_target())
        .effect(&prevent_next_damage(Recipients::target(SpecIx::new(0)), 2))])
    .card();
