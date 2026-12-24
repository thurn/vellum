// Generated from the card store by `just card header`: notes go below the end marker.
//! Leave in the Dust {3}{U}
//! Instant
//!
//! Return target nonland permanent to its owner's hand.
//! Draw a card.
// End of the generated card header.
// Provisional (unread f12fb1845ea6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeaveInTheDust
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&sequence(&[return_to_hand(target()), draw(you(), 1)]))])
    .card();
