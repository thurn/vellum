// Generated from the card store by `just card header`: notes go below the end marker.
//! Forbidden Ritual {2}{B}{B}
//! Sorcery
//!
//! Sacrifice a nontoken permanent. If you do, target opponent loses 2 life unless that player
//! sacrifices a permanent of their choice or discards a card. You may repeat this process any
//! number of times.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SACRIFICE: [CostPart; 1] = [CostPart::sacrifice(Filter::Any)];
const DISCARD: [CostPart; 1] = [CostPart::discard(Filter::Any)];
const EITHER: [Cost; 2] = [Cost::of_parts(&SACRIFICE), Cost::of_parts(&DISCARD)];
const EITHER_PART: [CostPart; 1] = [CostPart::OneOf(&EITHER)];

const PROCESS: Effect = sequence(&[
    sacrifice_chosen(you(), Filter::Not(&Filter::Token), 1),
    if_then(
        Condition::Did,
        &Effect::LoseLifeUnlessEach {
            players: target_player(),
            times: &Amount::Fixed(1),
            life: 2,
            cost: Cost::of_parts(&EITHER_PART),
        },
    ),
]);

pub static CARD: CardDef = Printed::ForbiddenRitual
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&may_repeat(you(), &PROCESS))])
    .card();
