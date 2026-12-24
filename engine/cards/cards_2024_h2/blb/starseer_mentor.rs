// Generated from the card store by `just card header`: notes go below the end marker.
//! Starseer Mentor {3}{W}{B}
//! Creature — Bat Warlock, 3/5
//!
//! Flying, vigilance
//! At the beginning of your end step, if you gained or lost life this turn, target opponent loses 3
//! life unless they sacrifice a nonland permanent of their choice or discard a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SACRIFICE: [CostPart; 1] = [CostPart::sacrifice(nonland())];
static DISCARD: [CostPart; 1] = [CostPart::discard(Filter::Any)];
static EITHER: [Cost; 2] = [Cost::of_parts(&SACRIFICE), Cost::of_parts(&DISCARD)];
static EITHER_PART: [CostPart; 1] = [CostPart::OneOf(&EITHER)];
static LOSE: Effect = lose_life(target_player(), 3);

pub static CARD: CardDef = Printed::StarseerMentor
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Any(&[
                Condition::GainedLifeThisTurn(Players::You),
                Condition::LostLifeThisTurn(Players::You),
            ]))
            .target(&TargetSpec::opponent())
            .effect(&Effect::Unless {
                effect: &LOSE,
                player: target_player(),
                cost: Cost::of_parts(&EITHER_PART),
            }),
    ])
    .card();
