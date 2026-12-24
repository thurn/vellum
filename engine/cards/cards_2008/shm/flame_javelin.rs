// Generated from the card store by `just card header`: notes go below the end marker.
//! Flame Javelin {2/R}{2/R}{2/R}
//! Instant
//!
//! ({2/R} can be paid with any two mana or with {R}. This card's mana value is 6.)
//! Flame Javelin deals 4 damage to any target.
// End of the generated card header.
// Provisional (unread fdfe017653ed, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlameJavelin
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(4))])
    .card();
