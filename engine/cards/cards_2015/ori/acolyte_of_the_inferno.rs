// Generated from the card store by `just card header`: notes go below the end marker.
//! Acolyte of the Inferno {2}{R}
//! Creature — Human Monk, 3/1
//!
//! Renown 1 (When this creature deals combat damage to a player, if it isn't renowned, put a +1/+1
//! counter on it and it becomes renowned.)
//! Whenever this creature becomes blocked by a creature, it deals 2 damage to that creature.
// End of the generated card header.
// Provisional (unread 95406c69ef53, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AcolyteOfTheInferno
    .abilities(&[
        Ability::renown(1),
        Ability::triggered(&const { Trigger::becomes_blocked_by(&Filter::Types(Types::CREATURE)) })
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(Objects::TriggeredOn),
                amount: Amount::Fixed(2),
            }),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (1, Reference::It),
        (2, Reference::That(ReferenceNoun::Creature)),
    ])])
    .card();
