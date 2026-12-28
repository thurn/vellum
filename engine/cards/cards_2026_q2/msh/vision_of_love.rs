// Generated from the card store by `just card header`: notes go below the end marker.
//! Vision of Love {1}{R}
//! Instant
//!
//! You may sacrifice an artifact or discard a card. If you do, draw two cards.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VisionOfLove
    .abilities(&[Ability::spell().effect(&sequence(&[
        may_pay_cost(
            you(),
            Cost::of(
                ManaCost::NONE,
                &[CostPart::OneOf(&[
                    Cost::part(&CostPart::sacrifice(Filter::Types(Types::ARTIFACT))),
                    Cost::part(&CostPart::discard(Filter::Any)),
                ])],
            ),
        ),
        if_then(Condition::Did, &draw(you(), 2)),
    ]))])
    .card();
