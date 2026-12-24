// Generated from the card store by `just card header`: notes go below the end marker.
//! Coruscation Mage {1}{R}
//! Creature — Otter Wizard, 2/2
//!
//! Offspring {2} (You may pay an additional {2} as you cast this spell. If you do, when this
//! creature enters, create a 1/1 token copy of it.)
//! Whenever you cast a noncreature spell, this creature deals 1 damage to each opponent.
// End of the generated card header.
// Provisional (unread 6a3aa9830771, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoruscationMage
    .abilities(&[
        Ability::offspring(),
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(
            &Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(1),
            },
        ),
    ])
    .casting(&[CastingOption::Offspring(mana("{2}"))])
    .excepts(&[CopyException::ONE_ONE])
    .card();
