// Generated from the card store by `just card header`: notes go below the end marker.
//! Renegade Doppelganger {1}{U}
//! Creature — Shapeshifter, 0/1
//!
//! Whenever another creature you control enters, you may have this creature become a copy of that
//! creature until end of turn. (If it does, it loses this ability for the rest of the turn.)
// End of the generated card header.
// Provisional (unread f568c59f5c3e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::RenegadeDoppelganger
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&may(
        you(),
        &become_copy(this(), Objects::TriggeredOn, Duration::EndOfTurn),
    ))])
    .card();
