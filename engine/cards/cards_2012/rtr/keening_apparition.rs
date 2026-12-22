// Generated from the card store by `just card header`: notes go below the end marker.
//! Keening Apparition {1}{W}
//! Creature — Spirit, 2/2
//!
//! Sacrifice this creature: Destroy target enchantment.
// End of the generated card header.
// Phase draft 7a2037cdea0f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KeeningApparition
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ENCHANTMENT),
        ))
        .effect(&destroy(target()))])
    .card();
