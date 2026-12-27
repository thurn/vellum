// Generated from the card store by `just card header`: notes go below the end marker.
//! Familiar's Ruse {U}{U}
//! Instant
//!
//! As an additional cost to cast this spell, return a creature you control to its owner's hand.
//! Counter target spell.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FamiliarsRuse
    .additional_cost(&[CostPart::return_to_hand(Filter::Types(Types::CREATURE))])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&counter(target()))])
    .card();
