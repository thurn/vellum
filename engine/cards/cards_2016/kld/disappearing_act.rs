// Generated from the card store by `just card header`: notes go below the end marker.
//! Disappearing Act {1}{U}{U}
//! Instant
//!
//! As an additional cost to cast this spell, return a permanent you control to its owner's hand.
//! Counter target spell.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DisappearingAct
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&counter(target()))])
    .additional_cost(&[CostPart::return_to_hand(Filter::Any)])
    .card();
