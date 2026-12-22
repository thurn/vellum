// Generated from the card store by `just card header`: notes go below the end marker.
//! Treefolk Healer {4}{G}
//! Creature — Treefolk Cleric, 2/3
//!
//! {2}{W}, {T}: Prevent the next 2 damage that would be dealt to any target this turn.
// End of the generated card header.
// Phase draft bb4b3f33265c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::TreefolkHealer
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::any_target())
            .effect(&prevent_next_damage(Recipients::target(SpecIx::new(0)), 2)),
    ])
    .card();
