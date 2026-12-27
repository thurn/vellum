// Generated from the card store by `just card header`: notes go below the end marker.
//! Sphinx's Herald {U}
//! Artifact Creature — Vedalken Wizard, 1/1
//!
//! {2}{U}, {T}, Sacrifice a white creature, a blue creature, and a black creature: Search your
//! library for a card named Sphinx Sovereign, put it onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SphinxsHerald
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{U}"),
        &[
            CostPart::TAP,
            CostPart::sacrifice_one_of_each(&[
                Filter::All(&[creature(), Filter::Colors(Colors::WHITE)]),
                Filter::All(&[creature(), Filter::Colors(Colors::BLUE)]),
                Filter::All(&[creature(), Filter::Colors(Colors::BLACK)]),
            ]),
        ],
    ))
    .effect(&search(
        you(),
        Filter::Named("Sphinx Sovereign"),
        Found::OntoBattlefield,
    ))])
    .card();
