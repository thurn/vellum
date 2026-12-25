// Generated from the card store by `just card header`: notes go below the end marker.
//! Verdant Sun's Avatar {5}{G}{G}
//! Creature — Dinosaur Avatar, 5/5
//!
//! Whenever this creature or another creature you control enters, you gain life equal to that
//! creature's toughness.
// End of the generated card header.
// Provisional (unread af058fbf98eb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::VerdantSunsAvatar
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&Effect::GainLife {
        player: you(),
        amount: Amount::Toughness(Objects::TriggeredOn),
    })])
    .card();
