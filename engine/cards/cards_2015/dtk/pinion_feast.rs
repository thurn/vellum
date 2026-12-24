// Generated from the card store by `just card header`: notes go below the end marker.
//! Pinion Feast {4}{G}
//! Instant
//!
//! Destroy target creature with flying. Bolster 2. (Choose a creature with the least toughness
//! among creatures you control and put two +1/+1 counters on it.)
// End of the generated card header.
// Provisional (unread 51d3157fd90f, rulings, ui): `just set debt` says what is left to settle.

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
