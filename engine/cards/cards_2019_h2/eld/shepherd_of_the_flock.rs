// Generated from the card store by `just card header`: notes go below the end marker.
//! Shepherd of the Flock {1}{W}
//! Creature — Human Peasant, 3/1
//!
//! Usher to Safety {W}
//! Instant — Adventure
//!
//! Return target permanent you control to its owner's hand. (Then exile this card. You may cast the
//! creature later from exile.)
// End of the generated card header.
// Phase draft 1514b4a2597f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::ShepherdOfTheFlock,
    PrintedShape::ShepherdOfTheFlock,
    &[
        Printed::ShepherdOfTheFlock,
        Printed::UsherToSafety.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Whose(&Players::You),
            ))
            .effect(&return_to_hand(target()))]),
    ],
);
