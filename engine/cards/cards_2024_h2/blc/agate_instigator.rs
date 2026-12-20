// Generated from the card store by `just card header`: notes go below the end marker.
//! Agate Instigator {1}{R}
//! Creature — Lizard Rogue, 1/3
//!
//! Offspring {1}{R} (You may pay an additional {1}{R} as you cast this spell. If you do, when this
//! creature enters, create a 1/1 token copy of it.)
//! Whenever another creature you control enters, this creature deals 1 damage to each opponent.
// End of the generated card header.
// Phase draft a2bfc919f13c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::AgateInstigator
    .abilities(&[
        Ability::offspring(),
        Ability::triggered(&TRIGGER_0).effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(1),
        }),
    ])
    .casting(&[CastingOption::Offspring(mana("{1}{R}"))])
    .excepts(&[CopyException::ONE_ONE])
    .card();
