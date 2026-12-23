// Generated from the card store by `just card header`: notes go below the end marker.
//! Return to the Earth {3}{G}
//! Instant
//!
//! Destroy target artifact, enchantment, or creature with flying.
// End of the generated card header.
// Phase draft 0832fdf39d4c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReturnToTheEarth
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::FLYING),
                ]),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
