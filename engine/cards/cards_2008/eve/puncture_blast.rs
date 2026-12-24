// Generated from the card store by `just card header`: notes go below the end marker.
//! Puncture Blast {2}{R}
//! Instant
//!
//! Wither (This deals damage to creatures in the form of -1/-1 counters.)
//! Puncture Blast deals 3 damage to any target.
// End of the generated card header.
// Provisional (unread 2fac6cc23e51, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PunctureBlast
    .keywords(Keywords::WITHER)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(3))])
    .card();
