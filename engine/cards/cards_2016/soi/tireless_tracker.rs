// Generated from the card store by `just card header`: notes go below the end marker.
//! Tireless Tracker {2}{G}
//! Creature — Human Scout, 3/2
//!
//! Landfall — Whenever a land you control enters, investigate. (Create a Clue token. It's an
//! artifact with "{2}, Sacrifice this token: Draw a card.")
//! Whenever you sacrifice a Clue, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread e295ed6d4981, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::TirelessTracker
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .landfall()
            .effect(&investigate()),
        Ability::triggered(
            &const {
                Trigger::sacrifices(
                    Players::You,
                    vellum_card::Subject::A(Filter::Subtype(Subtype::Clue)),
                )
            },
        )
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card()
    .creating(&[&crate::tokens::CLUE]);
