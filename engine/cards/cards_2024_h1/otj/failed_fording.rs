// Generated from the card store by `just card header`: notes go below the end marker.
//! Failed Fording {1}{U}
//! Instant
//!
//! Return target nonland permanent to its owner's hand. If you control a Desert, surveil 1. (Look
//! at the top card of your library. You may put it into your graveyard.)
// End of the generated card header.
// Phase draft 3ad9c83ec5a9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FailedFording
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&sequence(&[
            return_to_hand(target()),
            if_then(
                Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Desert),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &surveil(you(), 1),
            ),
        ]))])
    .card();
