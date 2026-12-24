// Generated from the card store by `just card header`: notes go below the end marker.
//! Blinkmoth Infusion {12}{U}{U}
//! Instant
//!
//! Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
//! Untap all artifacts.
// End of the generated card header.
// Provisional (unread 79ddc70c970e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlinkmothInfusion
    .abilities(&[
        Ability::affinity(&AFFINITY_FOR_ARTIFACTS),
        Ability::spell().effect(&Effect::Untap(permanents(Filter::Types(Types::ARTIFACT)))),
    ])
    .card();
