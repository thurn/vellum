// Generated from the card store by `just card header`: notes go below the end marker.
//! Seraph Sanctuary
//! Land
//!
//! When this land enters, you gain 1 life.
//! Whenever an Angel you control enters, you gain 1 life.
//! {T}: Add {C}.
// End of the generated card header.
// Phase draft 41ec94765f40: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Angel),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::SeraphSanctuary
    .abilities(&[
        when_enters(&gain_life(you(), 1)),
        Ability::triggered(&TRIGGER_0).effect(&gain_life(you(), 1)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
    ])
    .card();
