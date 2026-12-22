// Generated from the card store by `just card header`: notes go below the end marker.
//! The Spirit Oasis {2}{U}
//! Legendary Enchantment — Shrine
//!
//! When The Spirit Oasis enters, draw a card for each Shrine you control.
//! Whenever another Shrine you control enters, draw a card.
// End of the generated card header.
// Phase draft d0e7afbb638a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Shrine),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::TheSpiritOasis
    .abilities(&[
        when_enters(&Effect::Draw {
            player: you(),
            count: Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Shrine),
                Filter::Whose(&Players::You),
            ]))),
        }),
        Ability::triggered(&TRIGGER_0).effect(&draw(you(), 1)),
    ])
    .card();
