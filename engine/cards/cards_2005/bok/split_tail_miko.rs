// Generated from the card store by `just card header`: notes go below the end marker.
//! Split-Tail Miko {1}{W}
//! Creature — Fox Cleric, 1/1
//!
//! {W}, {T}: Prevent the next 2 damage that would be dealt to any target this turn.
// End of the generated card header.
// Phase draft 898beb4acab1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::SplitTailMiko
    .abilities(
        &[Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::any_target())
            .effect(&prevent_next_damage(Recipients::target(SpecIx::new(0)), 2))],
    )
    .card();
