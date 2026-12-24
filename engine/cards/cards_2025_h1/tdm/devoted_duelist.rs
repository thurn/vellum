// Generated from the card store by `just card header`: notes go below the end marker.
//! Devoted Duelist {1}{R}
//! Creature — Goblin Monk, 2/1
//!
//! Haste
//! Flurry — Whenever you cast your second spell each turn, this creature deals 1 damage to each
//! opponent.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DevotedDuelist
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::triggered(
        &Trigger::casts(you(), Filter::Any).numbered(CastNumber::ByCaster(2)),
    )
    .effect(&Effect::DealDamage {
        to: Recipients::Players(each_opponent()),
        amount: Amount::Fixed(1),
    })])
    .flavor_words(&[FlavorWord::new(0, "Flurry")])
    .card();
