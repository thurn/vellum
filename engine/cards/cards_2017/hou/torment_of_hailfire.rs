// Generated from the card store by `just card header`: notes go below the end marker.
//! Torment of Hailfire {X}{B}{B}
//! Sorcery
//!
//! Repeat the following process X times. Each opponent loses 3 life unless that player sacrifices a
//! nonland permanent of their choice or discards a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SACRIFICE: [CostPart; 1] = [CostPart::sacrifice(nonland())];
static DISCARD: [CostPart; 1] = [CostPart::discard(Filter::Any)];
static EITHER: [Cost; 2] = [Cost::of_parts(&SACRIFICE), Cost::of_parts(&DISCARD)];
static EITHER_PART: [CostPart; 1] = [CostPart::OneOf(&EITHER)];

pub static CARD: CardDef = Printed::TormentOfHailfire
    .abilities(&[Ability::spell().effect(&Effect::LoseLifeUnlessEach {
        players: each_opponent(),
        times: &Amount::X,
        life: 3,
        cost: Cost::of_parts(&EITHER_PART),
    })])
    .card();
