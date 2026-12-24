// Generated from the card store by `just card header`: notes go below the end marker.
//! Osseous Sticktwister {1}{B}
//! Artifact Creature — Scarecrow, 2/2
//!
//! Lifelink
//! Delirium — At the beginning of your end step, if there are four or more card types among cards
//! in your graveyard, each opponent may sacrifice a nonland permanent of their choice or discard a
//! card. Then this creature deals damage equal to its power to each opponent who didn't sacrifice a
//! permanent or discard a card this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SACRIFICE: [CostPart; 1] = [CostPart::sacrifice(nonland())];
static DISCARD: [CostPart; 1] = [CostPart::discard(Filter::Any)];
static EITHER: [Cost; 2] = [Cost::of_parts(&SACRIFICE), Cost::of_parts(&DISCARD)];
static EITHER_PART: [CostPart; 1] = [CostPart::OneOf(&EITHER)];

/// One event with one source, so lifelink gains the damage of every opponent together.
static HIT_THE_REST: Effect = Effect::DealDamage {
    to: Recipients::Players(Players::Unpaid),
    amount: Amount::Power(Objects::This),
};

pub static CARD: CardDef = Printed::OsseousSticktwister
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::CardTypesAmong(&graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(4),
            ))
            .effect(&each_may_pay(
                each_opponent(),
                Cost::of_parts(&EITHER_PART),
                &HIT_THE_REST,
            )),
    ])
    .flavor_words(&[FlavorWord::new(0, "Delirium")])
    .card();
