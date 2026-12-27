// Generated from the card store by `just card header`: notes go below the end marker.
//! Indulgent Tormentor {3}{B}{B}
//! Creature — Demon, 5/3
//!
//! Flying
//! At the beginning of your upkeep, draw a card unless target opponent sacrifices a creature of
//! their choice or pays 3 life.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SACRIFICE: [CostPart; 1] = [CostPart::sacrifice(Filter::Types(Types::CREATURE))];
static PAY: [CostPart; 1] = [CostPart::Life(3)];
static EITHER: [Cost; 2] = [Cost::of_parts(&SACRIFICE), Cost::of_parts(&PAY)];
static EITHER_PART: [CostPart; 1] = [CostPart::OneOf(&EITHER)];

pub static CARD: CardDef = Printed::IndulgentTormentor
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::opponent())
            .effect(&unless(
                &draw(you(), 1),
                target_player(),
                Cost::of_parts(&EITHER_PART),
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
