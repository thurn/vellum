// Generated from the card store by `just card header`: notes go below the end marker.
//! Amulet of Kroog {2}
//! Artifact
//!
//! {2}, {T}: Prevent the next 1 damage that would be dealt to any target this turn.
// End of the generated card header.
// Phase draft c45869a6d5af: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::AmuletOfKroog
    .abilities(
        &[Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::any_target())
            .effect(&prevent_next_damage(Recipients::target(SpecIx::new(0)), 1))],
    )
    .card();
