// Generated from the card store by `just card header`: notes go below the end marker.
//! Yoshimaru, Ever Faithful {W}
//! Legendary Creature — Dog, 1/1
//!
//! Whenever another legendary permanent you control enters, put a +1/+1 counter on Yoshimaru.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (unread 88f56d65c17e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Whose(&Players::You),
        Filter::Supertypes(Supertypes::LEGENDARY),
    ])),
);

pub static CARD: CardDef = Printed::YoshimaruEverFaithful
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .card();
