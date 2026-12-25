// Generated from the card store by `just card header`: notes go below the end marker.
//! Juniper Order Ranger {3}{G}{W}
//! Creature — Human Knight Ranger, 2/4
//!
//! Whenever another creature you control enters, put a +1/+1 counter on that creature and a +1/+1
//! counter on this creature.
// End of the generated card header.
// Provisional (unread e970ecb98756, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::JuniperOrderRanger
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
        add_counters(that_card(), CounterKind::PlusOne, 1),
        add_counters(this(), CounterKind::PlusOne, 1),
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::AndShared])
        .refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();
