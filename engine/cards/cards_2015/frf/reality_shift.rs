// Generated from the card store by `just card header`: notes go below the end marker.
//! Reality Shift {1}{U}
//! Instant
//!
//! Exile target creature. Its controller manifests the top card of their library. (That player puts
//! the top card of their library onto the battlefield face down as a 2/2 creature. If it's a
//! creature card, it can be turned face up any time for its mana cost.)
// End of the generated card header.
// Provisional (unread 284b4ab88678, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RealityShift
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            exile(target()),
            Effect::manifest_top(&Players::ControllerOf(target()), 1),
        ]))])
    .card();
