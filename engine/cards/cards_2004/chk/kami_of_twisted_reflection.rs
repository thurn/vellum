// Generated from the card store by `just card header`: notes go below the end marker.
//! Kami of Twisted Reflection {1}{U}{U}
//! Creature — Spirit, 2/2
//!
//! Sacrifice this creature: Return target creature you control to its owner's hand.
// End of the generated card header.
// Phase draft f0092b2fbf8e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KamiOfTwistedReflection
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
