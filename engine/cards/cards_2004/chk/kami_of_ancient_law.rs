// Generated from the card store by `just card header`: notes go below the end marker.
//! Kami of Ancient Law {1}{W}
//! Creature — Spirit, 2/2
//!
//! Sacrifice this creature: Destroy target enchantment.
// End of the generated card header.
// Phase draft 8d33880bf8c1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KamiOfAncientLaw
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ENCHANTMENT),
        ))
        .effect(&destroy(target()))])
    .card();
