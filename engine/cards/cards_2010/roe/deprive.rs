// Generated from the card store by `just card header`: notes go below the end marker.
//! Deprive {U}{U}
//! Instant
//!
//! As an additional cost to cast this spell, return a land you control to its owner's hand.
//! Counter target spell.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Deprive
    .additional_cost(&[CostPart::return_to_hand(Filter::Types(Types::LAND))])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&counter(target()))])
    .card();
