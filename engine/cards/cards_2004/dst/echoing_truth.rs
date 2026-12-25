// Generated from the card store by `just card header`: notes go below the end marker.
//! Echoing Truth {1}{U}
//! Instant
//!
//! Return target nonland permanent and all other permanents with the same name as that permanent to
//! their owners' hands.
// End of the generated card header.
// Provisional (unread 66eaf8964e6a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EchoingTruth
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&return_to_hand(Objects::And(
            &target(),
            &Objects::Other(&permanents(Filter::SameNameAs(&target()))),
        )))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Permanent))])])
    .card();
