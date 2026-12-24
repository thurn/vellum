// Generated from the card store by `just card header`: notes go below the end marker.
//! Flame Javelin {2/R}{2/R}{2/R}
//! Instant
//!
//! ({2/R} can be paid with any two mana or with {R}. This card's mana value is 6.)
//! Flame Javelin deals 4 damage to any target.
// End of the generated card header.
// Phase draft fdfe017653ed: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlameJavelin
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(4))])
    .card();
