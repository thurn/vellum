// Generated from the card store by `just card header`: notes go below the end marker.
//! Felidar Cub {1}{W}
//! Creature — Cat Beast, 2/2
//!
//! Sacrifice this creature: Destroy target enchantment.
// End of the generated card header.
// Phase draft 32fd85c8dc6f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FelidarCub
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ENCHANTMENT),
        ))
        .effect(&destroy(target()))])
    .card();
