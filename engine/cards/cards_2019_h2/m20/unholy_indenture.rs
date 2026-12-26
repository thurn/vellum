// Generated from the card store by `just card header`: notes go below the end marker.
//! Unholy Indenture {2}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! When enchanted creature dies, return that card to the battlefield under your control with a
//! +1/+1 counter on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DIES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::AttachedTo,
);

pub static CARD: CardDef = Printed::UnholyIndenture
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&DIES).effect(&put_onto_battlefield(&vellum_card::PutOnto {
            counters: &[(CounterKind::PlusOne, Amount::Fixed(1))],
            ..onto_battlefield_under(that_card(), you())
        })),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .card();
