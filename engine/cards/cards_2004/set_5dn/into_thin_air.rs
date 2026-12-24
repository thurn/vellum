// Generated from the card store by `just card header`: notes go below the end marker.
//! Into Thin Air {5}{U}
//! Instant
//!
//! Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
//! Return target artifact to its owner's hand.
// End of the generated card header.
// Provisional (unread 2d842840efca, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IntoThinAir
    .abilities(&[
        Ability::affinity(&AFFINITY_FOR_ARTIFACTS),
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();
