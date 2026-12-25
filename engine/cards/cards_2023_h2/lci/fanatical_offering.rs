// Generated from the card store by `just card header`: notes go below the end marker.
//! Fanatical Offering {1}{B}
//! Instant
//!
//! As an additional cost to cast this spell, sacrifice an artifact or creature.
//! Draw two cards and create a Map token. (It's an artifact with "{1}, {T}, Sacrifice this token:
//! Target creature you control explores. Activate only as a sorcery.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::MAP;

pub static CARD: CardDef = Printed::FanaticalOffering
    .additional_cost(&[CostPart::sacrifice(Filter::Types(
        Types::ARTIFACT.union(Types::CREATURE),
    ))])
    .abilities(&[
        Ability::spell().effect(&sequence(&[draw(you(), 2), create_tokens(you(), &MAP, 1)]))
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card()
    .creating(&[&MAP]);
