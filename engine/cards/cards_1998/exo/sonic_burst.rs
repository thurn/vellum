// Generated from the card store by `just card header`: notes go below the end marker.
//! Sonic Burst {1}{R}
//! Instant
//!
//! As an additional cost to cast this spell, discard a card at random.
//! Sonic Burst deals 4 damage to any target.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SonicBurst
    .additional_cost(&[CostPart::discard_at_random(1)])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(4))])
    .card();
