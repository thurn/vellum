// Generated from the card store by `just card header`: notes go below the end marker.
//! Torch Courier {R}
//! Creature — Goblin, 1/1
//!
//! Haste
//! Sacrifice this creature: Another target creature gains haste until end of turn.
// End of the generated card header.
// Phase draft cb690f717b9c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TorchCourier
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        ))])
    .card();
