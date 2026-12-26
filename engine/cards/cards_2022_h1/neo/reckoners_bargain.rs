// Generated from the card store by `just card header`: notes go below the end marker.
//! Reckoner's Bargain {1}{B}
//! Instant
//!
//! As an additional cost to cast this spell, sacrifice an artifact or creature.
//! You gain life equal to the sacrificed permanent's mana value. Draw two cards.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SACRIFICE: CostPart =
    CostPart::sacrifice(Filter::Types(Types::ARTIFACT.union(Types::CREATURE)));

pub static CARD: CardDef = Printed::ReckonersBargain
    .additional_cost(&[SACRIFICE])
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::GainLife {
            player: you(),
            amount: Amount::ManaValue(Objects::Paid(CostAction::Sacrifice)),
        },
        draw(you(), 2),
    ]))])
    .card();
