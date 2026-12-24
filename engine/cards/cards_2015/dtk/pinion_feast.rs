// Generated from the card store by `just card header`: notes go below the end marker.
//! Pinion Feast {4}{G}
//! Instant
//!
//! Destroy target creature with flying. Bolster 2. (Choose a creature with the least toughness
//! among creatures you control and put two +1/+1 counters on it.)
// End of the generated card header.
// Phase draft 51d3157fd90f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PinionFeast
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ]),
        ))
        .effect(&sequence(&[destroy(target()), bolster(2)]))])
    .card();
