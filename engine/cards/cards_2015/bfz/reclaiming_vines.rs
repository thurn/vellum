// Generated from the card store by `just card header`: notes go below the end marker.
//! Reclaiming Vines {2}{G}{G}
//! Sorcery
//!
//! Destroy target artifact, enchantment, or land.
// End of the generated card header.
// Phase draft e90b6accbf92: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReclaimingVines
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
                Filter::Types(Types::LAND),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
