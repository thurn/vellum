// Generated from the card store by `just card header`: notes go below the end marker.
//! Glint-Horn Buccaneer {1}{R}{R}
//! Creature — Minotaur Pirate, 2/4
//!
//! Haste
//! Whenever you discard a card, this creature deals 1 damage to each opponent.
//! {1}{R}, Discard a card: Draw a card. Activate only if this creature is attacking.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlintHornBuccaneer
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::discards(Players::You)).effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(1),
        }),
        Ability::activated(Cost::of(
            mana("{1}{R}"),
            &[CostPart::discard(Filter::Any)],
        ))
        .only_if(&Condition::Is(this(), Filter::Attacking))
        .effect(&draw(you(), 1)),
    ])
    .card();
