// Generated from the card store by `just card header`: notes go below the end marker.
//! Bitter Triumph {1}{B}
//! Instant
//!
//! As an additional cost to cast this spell, discard a card or pay 3 life.
//! Destroy target creature or planeswalker.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BitterTriumph
    .additional_cost(&[CostPart::OneOf(&[
        Cost::part(&CostPart::discard(Filter::Any)),
        Cost::part(&CostPart::Life(3)),
    ])])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
