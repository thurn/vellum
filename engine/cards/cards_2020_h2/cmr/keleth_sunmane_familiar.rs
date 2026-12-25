// Generated from the card store by `just card header`: notes go below the end marker.
//! Keleth, Sunmane Familiar {1}{W}
//! Legendary Creature — Horse, 1/1
//!
//! Whenever a commander you control attacks, put a +1/+1 counter on it.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (unread 9c125a935288, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Whose(&Players::You),
        Filter::Commander,
    ])),
);

pub static CARD: CardDef = Printed::KelethSunmaneFamiliar
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&add_counters(that_card(), CounterKind::PlusOne, 1)),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
