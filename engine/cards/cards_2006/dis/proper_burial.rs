// Generated from the card store by `just card header`: notes go below the end marker.
//! Proper Burial {3}{W}
//! Enchantment
//!
//! Whenever a creature you control dies, you gain life equal to that creature's toughness.
// End of the generated card header.
// Provisional (unread 6e3a6bd6c486, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ProperBurial
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&Effect::GainLife {
        player: you(),
        amount: Amount::Toughness(Objects::TriggeredOn),
    })])
    .card();
