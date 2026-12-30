// Generated from the card store by `just card header`: notes go below the end marker.
//! Kaervek's Spite {B}{B}{B}
//! Instant
//!
//! As an additional cost to cast this spell, sacrifice all permanents you control and discard your
//! hand.
//! Target player loses 5 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KaerveksSpite
    .additional_cost(&[CostPart::sacrifice_all(Filter::Any), CostPart::DiscardHand])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&lose_life(target_player(), 5))])
    .card();
