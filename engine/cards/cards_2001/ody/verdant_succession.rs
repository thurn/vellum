// Generated from the card store by `just card header`: notes go below the end marker.
//! Verdant Succession {4}{G}
//! Enchantment
//!
//! Whenever a green nontoken creature dies, that creature's controller may search their library for
//! a card with the same name as that creature, put it onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::Subject;

const DIES: Trigger = Trigger::of(
    TriggerEvent::Dies,
    Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Colors(Colors::GREEN),
        Filter::Not(&Filter::Token),
    ])),
);

pub static CARD: CardDef = Printed::VerdantSuccession
    .abilities(&[Ability::triggered(&DIES).effect(&may(
        controller_of(Objects::TriggeredOn),
        &search(
            controller_of(Objects::TriggeredOn),
            Filter::SameNameAs(&Objects::TriggeredOn),
            Found::OntoBattlefield,
        ),
    ))])
    .card();
