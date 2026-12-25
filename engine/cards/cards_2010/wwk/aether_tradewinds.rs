// Generated from the card store by `just card header`: notes go below the end marker.
//! Aether Tradewinds {2}{U}
//! Instant
//!
//! Return target permanent you control and target permanent you don't control to their owners'
//! hands.
// End of the generated card header.
// Provisional (unread 50b624fe4a95, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AetherTradewinds
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(TargetKind::Permanent, Filter::Whose(&Players::You)),
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Whose(&Players::You)),
            ),
        ])
        .effect(&return_to_hand(Objects::And(&target(), &nth_target(1))))])
    .card();
