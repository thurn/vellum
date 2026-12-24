// Generated from the card store by `just card header`: notes go below the end marker.
//! Forerunner of the Coalition {2}{B}
//! Creature — Human Pirate, 2/2
//!
//! When this creature enters, you may search your library for a Pirate card, reveal it, then
//! shuffle and put that card on top.
//! Whenever another Pirate you control enters, each opponent loses 1 life.
// End of the generated card header.
// Phase draft 7e51c15ba1f0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Pirate),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ForerunnerOfTheCoalition
    .abilities(&[
        when_enters(&may(
            you(),
            &search(
                you(),
                Filter::Subtype(Subtype::Pirate),
                Found::RevealOnTopAfterShuffle,
            ),
        )),
        Ability::triggered(&TRIGGER_0).effect(&lose_life(each_opponent(), 1)),
    ])
    .card();
