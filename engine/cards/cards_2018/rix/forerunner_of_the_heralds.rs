// Generated from the card store by `just card header`: notes go below the end marker.
//! Forerunner of the Heralds {3}{G}
//! Creature — Merfolk Scout, 3/2
//!
//! When this creature enters, you may search your library for a Merfolk card, reveal it, then
//! shuffle and put that card on top.
//! Whenever another Merfolk you control enters, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 698eca970f27, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Merfolk),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ForerunnerOfTheHeralds
    .abilities(&[
        when_enters(&may(
            you(),
            &search(
                you(),
                Filter::Subtype(Subtype::Merfolk),
                Found::RevealOnTopAfterShuffle,
            ),
        )),
        Ability::triggered(&TRIGGER_0).effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
