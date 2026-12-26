// Generated from the card store by `just card header`: notes go below the end marker.
//! Geistwave {1}{U}
//! Instant
//!
//! Return target nonland permanent to its owner's hand. If you controlled that permanent, draw a
//! card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Geistwave
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&sequence(&[
            return_to_hand(target()),
            if_then(
                Condition::WasControlledBy(target(), &Players::You),
                &draw(you(), 1),
            ),
        ]))])
    .card();
