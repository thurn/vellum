// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightning Blast {3}{R}
//! Instant
//!
//! Lightning Blast deals 4 damage to any target.
// End of the generated card header.
// Provisional (unread 00930c2178cc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LightningBlast
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(4))])
    .card();
