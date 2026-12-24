// Generated from the card store by `just card header`: notes go below the end marker.
//! Perforating Artist {1}{B}{R}
//! Creature — Devil, 3/2
//!
//! Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
//! Raid — At the beginning of your end step, if you attacked this turn, each opponent loses 3 life
//! unless that player sacrifices a nonland permanent of their choice or discards a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SACRIFICE: [CostPart; 1] = [CostPart::sacrifice(nonland())];
static DISCARD: [CostPart; 1] = [CostPart::discard(Filter::Any)];
static EITHER: [Cost; 2] = [Cost::of_parts(&SACRIFICE), Cost::of_parts(&DISCARD)];
static EITHER_PART: [CostPart; 1] = [CostPart::OneOf(&EITHER)];

pub static CARD: CardDef = Printed::PerforatingArtist
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::triggered(&Trigger::step(TurnStep::End, you()))
        .only_if(&Condition::AttackedThisTurn(you()))
        .effect(&Effect::LoseLifeUnlessEach {
            players: each_opponent(),
            times: &Amount::Fixed(1),
            life: 3,
            cost: Cost::of_parts(&EITHER_PART),
        })])
    .flavor_words(&[FlavorWord::new(0, "Raid")])
    .card();
