// Generated from the card store by `just card header`: notes go below the end marker.
//! Deadly Dispute {1}{B}
//! Instant
//!
//! As an additional cost to cast this spell, sacrifice an artifact or creature.
//! Draw two cards and create a Treasure token. (It's an artifact with "{T}, Sacrifice this token:
//! Add one mana of any color.")
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

const SACRIFICE: CostPart =
    CostPart::sacrifice(Filter::Types(Types::ARTIFACT.union(Types::CREATURE)));

pub static CARD: CardDef = Printed::DeadlyDispute
    .additional_cost(&[SACRIFICE])
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 2),
        create_tokens(you(), &TREASURE, 1),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card()
    .creating(&[&TREASURE]);
