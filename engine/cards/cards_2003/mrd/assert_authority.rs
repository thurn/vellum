// Generated from the card store by `just card header`: notes go below the end marker.
//! Assert Authority {5}{U}{U}
//! Instant
//!
//! Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
//! Counter target spell. If that spell is countered this way, exile it instead of putting it into
//! its owner's graveyard.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AssertAuthority
    .abilities(&[
        Ability::affinity(&AFFINITY_FOR_ARTIFACTS),
        Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&counter_and_exile(target())),
    ])
    .card();
