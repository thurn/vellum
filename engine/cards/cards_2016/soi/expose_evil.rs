// Generated from the card store by `just card header`: notes go below the end marker.
//! Expose Evil {1}{W}
//! Instant
//!
//! Tap up to two target creatures.
//! Investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a
//! card.")
// End of the generated card header.
// Provisional (unread 82783434d0e2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::ExposeEvil
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[Effect::Tap(target()), investigate()]))])
    .card()
    .creating(&[&crate::tokens::CLUE]);
