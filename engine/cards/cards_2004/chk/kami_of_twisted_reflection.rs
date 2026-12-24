// Generated from the card store by `just card header`: notes go below the end marker.
//! Kami of Twisted Reflection {1}{U}{U}
//! Creature — Spirit, 2/2
//!
//! Sacrifice this creature: Return target creature you control to its owner's hand.
// End of the generated card header.
// Provisional (unread f0092b2fbf8e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KamiOfTwistedReflection
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
