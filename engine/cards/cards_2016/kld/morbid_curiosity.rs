// Generated from the card store by `just card header`: notes go below the end marker.
//! Morbid Curiosity {1}{B}{B}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice an artifact or creature.
//! Draw cards equal to the mana value of the sacrificed permanent.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MorbidCuriosity
    .abilities(&[Ability::spell().effect(&Effect::Draw {
        player: you(),
        count: Amount::ManaValue(Objects::Paid(CostAction::Sacrifice)),
    })])
    .additional_cost(&[CostPart::sacrifice(Filter::Types(
        Types::ARTIFACT.union(Types::CREATURE),
    ))])
    .card();
