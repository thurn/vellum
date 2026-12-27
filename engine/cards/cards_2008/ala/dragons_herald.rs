// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragon's Herald {R}
//! Creature — Goblin Shaman, 1/1
//!
//! {2}{R}, {T}, Sacrifice a black creature, a red creature, and a green creature: Search your
//! library for a card named Hellkite Overlord, put it onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragonsHerald
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{R}"),
        &[
            CostPart::TAP,
            CostPart::sacrifice_one_of_each(&[
                Filter::All(&[creature(), Filter::Colors(Colors::BLACK)]),
                Filter::All(&[creature(), Filter::Colors(Colors::RED)]),
                Filter::All(&[creature(), Filter::Colors(Colors::GREEN)]),
            ]),
        ],
    ))
    .effect(&search(
        you(),
        Filter::Named("Hellkite Overlord"),
        Found::OntoBattlefield,
    ))])
    .card();
