// Generated from the card store by `just card header`: notes go below the end marker.
//! Stream of Consciousness {1}{U}
//! Instant — Arcane
//!
//! Target player shuffles up to four target cards from their graveyard into their library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StreamOfConsciousness
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::player(),
            TargetSpec::up_to(4, TargetKind::GraveyardCard, Filter::Any).owned_by_target(0),
        ])
        .effect(&shuffle_into(target_player(), nth_target(1)))])
    .card();
