// Generated from the card store by `just card header`: notes go below the end marker.
//! Troubled Healer {2}{W}
//! Creature — Human Cleric, 1/2
//!
//! Sacrifice a land: Prevent the next 2 damage that would be dealt to any target this turn.
// End of the generated card header.
// Phase draft 18d3fe301547: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::TroubledHealer
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::LAND,
        ))]))
        .target(&TargetSpec::any_target())
        .effect(&prevent_next_damage(Recipients::target(SpecIx::new(0)), 2)),
    ])
    .card();
