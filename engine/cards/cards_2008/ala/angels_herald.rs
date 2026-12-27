// Generated from the card store by `just card header`: notes go below the end marker.
//! Angel's Herald {W}
//! Creature — Human Cleric, 1/1
//!
//! {2}{W}, {T}, Sacrifice a green creature, a white creature, and a blue creature: Search your
//! library for a card named Empyrial Archangel, put it onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngelsHerald
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{W}"),
        &[
            CostPart::TAP,
            CostPart::sacrifice_one_of_each(&[
                Filter::All(&[creature(), Filter::Colors(Colors::GREEN)]),
                Filter::All(&[creature(), Filter::Colors(Colors::WHITE)]),
                Filter::All(&[creature(), Filter::Colors(Colors::BLUE)]),
            ]),
        ],
    ))
    .effect(&search(
        you(),
        Filter::Named("Empyrial Archangel"),
        Found::OntoBattlefield,
    ))])
    .card();
