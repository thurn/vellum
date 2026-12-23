// Generated from the card store by `just card header`: notes go below the end marker.
//! Withering Boon {1}{B}
//! Instant
//!
//! As an additional cost to cast this spell, pay 3 life.
//! Counter target creature spell.
// End of the generated card header.
// Phase draft 8d3ae714aa92: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WitheringBoon
    .additional_cost(&[CostPart::Life(3)])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&counter(target()))])
    .card();
