// Generated from the card store by `just card header`: notes go below the end marker.
//! Zoyowa Lava-Tongue {B}{R}
//! Legendary Creature — Goblin Warlock, 2/2
//!
//! Deathtouch
//! At the beginning of your end step, if you descended this turn, each opponent may discard a card
//! or sacrifice a permanent of their choice. Zoyowa deals 3 damage to each opponent who didn't.
//! (You descended if a permanent card was put into your graveyard from anywhere.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static DISCARD: [CostPart; 1] = [CostPart::discard(Filter::Any)];
static SACRIFICE: [CostPart; 1] = [CostPart::sacrifice(Filter::Any)];
static EITHER: [Cost; 2] = [Cost::of_parts(&DISCARD), Cost::of_parts(&SACRIFICE)];
static EITHER_PART: [CostPart; 1] = [CostPart::OneOf(&EITHER)];

pub static CARD: CardDef = Printed::ZoyowaLavaTongue
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&you_descended())
            .effect(&each_may_pay(
                each_opponent(),
                Cost::of_parts(&EITHER_PART),
                &Effect::DealDamage {
                    to: Recipients::Players(Players::Unpaid),
                    amount: Amount::Fixed(3),
                },
            )),
    ])
    .card();
