// Generated from the card store by `just card header`: notes go below the end marker.
//! Abjure {U}
//! Instant
//!
//! As an additional cost to cast this spell, sacrifice a blue permanent.
//! Counter target spell.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Abjure
    .additional_cost(&[CostPart::sacrifice(Filter::Colors(Colors::BLUE))])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&counter(target()))])
    .card();
