// Generated from the card store by `just card header`: notes go below the end marker.
//! Demand Answers {1}{R}
//! Instant
//!
//! As an additional cost to cast this spell, sacrifice an artifact or discard a card.
//! Draw two cards.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DemandAnswers
    .additional_cost(&[CostPart::OneOf(&[
        Cost::part(&CostPart::sacrifice(Filter::Types(Types::ARTIFACT))),
        Cost::part(&CostPart::discard(Filter::Any)),
    ])])
    .abilities(&[Ability::spell().effect(&draw(you(), 2))])
    .card();
