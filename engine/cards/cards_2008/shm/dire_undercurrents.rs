// Generated from the card store by `just card header`: notes go below the end marker.
//! Dire Undercurrents {3}{U/B}{U/B}
//! Enchantment
//!
//! Whenever a blue creature you control enters, you may have target player draw a card.
//! Whenever a black creature you control enters, you may have target player discard a card.
// End of the generated card header.
// Phase draft 329cbe062e13: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Colors(Colors::BLUE),
    ])),
);
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Colors(Colors::BLACK),
    ])),
);

pub static CARD: CardDef = Printed::DireUndercurrents
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .target(&TargetSpec::player())
            .effect(&may(you(), &draw(target_player(), 1))),
        Ability::triggered(&TRIGGER_1)
            .target(&TargetSpec::player())
            .effect(&may(you(), &discard(target_player(), 1))),
    ])
    .card();
