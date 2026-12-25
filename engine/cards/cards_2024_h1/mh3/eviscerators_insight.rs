// Generated from the card store by `just card header`: notes go below the end marker.
//! Eviscerator's Insight {1}{B}
//! Instant
//!
//! As an additional cost to cast this spell, sacrifice an artifact or creature.
//! Draw two cards.
//! Flashback {4}{B} (You may cast this card from your graveyard for its flashback cost and any
//! additional costs. Then exile it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EvisceratorsInsight
    .additional_cost(&[CostPart::sacrifice(Filter::Types(
        Types::ARTIFACT.union(Types::CREATURE),
    ))])
    .abilities(&[Ability::spell().effect(&draw(you(), 2))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{4}{B}"),
        parts: &[],
    }])
    .card();
