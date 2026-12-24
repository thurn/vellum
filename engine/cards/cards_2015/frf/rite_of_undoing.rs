// Generated from the card store by `just card header`: notes go below the end marker.
//! Rite of Undoing {4}{U}
//! Instant
//!
//! Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
//! Return target nonland permanent you control and target nonland permanent you don't control to
//! their owners' hands.
// End of the generated card header.
// Provisional (unread 21affb693d03, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiteOfUndoing
    .keywords(Keywords::DELVE)
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Not(&Filter::Types(Types::LAND)),
                    Filter::Whose(&Players::You),
                ]),
            ),
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Not(&Filter::Types(Types::LAND)),
                    Filter::Not(&Filter::Whose(&Players::You)),
                ]),
            ),
        ])
        .effect(&return_to_hand(Objects::And(&target(), &nth_target(1))))])
    .card();
