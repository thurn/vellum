// Generated from the card store by `just card header`: notes go below the end marker.
//! Enraged Flamecaster {2}{R}
//! Creature — Elemental Sorcerer, 3/2
//!
//! Reach
//! Whenever you cast a spell with mana value 4 or greater, this creature deals 2 damage to each
//! opponent.
// End of the generated card header.
// Provisional (unread 17643cceb7e6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnragedFlamecaster
    .keywords(Keywords::REACH)
    .abilities(&[Ability::triggered(
        &const { Trigger::casts(Players::You, mana_value_at_least(4)) },
    )
    .effect(&Effect::DealDamage {
        to: Recipients::Players(each_opponent()),
        amount: Amount::Fixed(2),
    })])
    .card();
