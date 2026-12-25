// Generated from the card store by `just card header`: notes go below the end marker.
//! X-23, Deadly Weapon {2}{G}
//! Legendary Creature — Mutant Berserker Hero, 3/3
//!
//! Whenever another Mutant you control enters, put a +1/+1 counter on that creature and a +1/+1
//! counter on X-23.
// End of the generated card header.
// Provisional (unread 75decba310b0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Mutant),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::X23DeadlyWeapon
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
        add_counters(that_card(), CounterKind::PlusOne, 1),
        add_counters(this(), CounterKind::PlusOne, 1),
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::AndShared])
        .refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();
