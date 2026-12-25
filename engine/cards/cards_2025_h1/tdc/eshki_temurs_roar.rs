// Generated from the card store by `just card header`: notes go below the end marker.
//! Eshki, Temur's Roar {G}{U}{R}
//! Legendary Creature — Human Warrior, 2/2
//!
//! Whenever you cast a creature spell, put a +1/+1 counter on Eshki. If that spell's power is 4 or
//! greater, draw a card. If that spell's power is 6 or greater, Eshki deals damage equal to Eshki's
//! power to each opponent.
// End of the generated card header.
// Provisional (unread 93589fb8322b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EshkiTemursRoar
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Types(Types::CREATURE),
    ))
    .effect(&sequence(&[
        add_counters(this(), CounterKind::PlusOne, 1),
        if_then(
            Condition::Compare(
                Amount::Power(Objects::TriggeredOn),
                Comparison::AtLeast,
                Amount::Fixed(4),
            ),
            &draw(you(), 1),
        ),
        if_then(
            Condition::Compare(
                Amount::Power(Objects::TriggeredOn),
                Comparison::AtLeast,
                Amount::Fixed(6),
            ),
            &Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Power(Objects::This),
            },
        ),
    ]))])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::That(ReferenceNoun::Spell)),
        (2, Reference::That(ReferenceNoun::Spell)),
        (4, Reference::Name),
    ])])
    .card();
