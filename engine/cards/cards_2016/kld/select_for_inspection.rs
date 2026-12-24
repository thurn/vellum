// Generated from the card store by `just card header`: notes go below the end marker.
//! Select for Inspection {U}
//! Instant
//!
//! Return target tapped creature to its owner's hand. Scry 1. (Look at the top card of your
//! library. You may put that card on the bottom.)
// End of the generated card header.
// Provisional (unread 1a4afdcd72a0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SelectForInspection
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
        ))
        .effect(&sequence(&[return_to_hand(target()), scry(you(), 1)]))])
    .card();
