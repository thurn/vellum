// Generated from the card store by `just card header`: notes go below the end marker.
//! Force Spike {U}
//! Instant
//!
//! Counter target spell unless its controller pays {1}.
// End of the generated card header.
// Provisional (unread 4442413add55, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForceSpike
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&unless_its_controller_pays(&counter(target()), mana("{1}")))])
    .card();
