// Generated from the card store by `just card header`: notes go below the end marker.
//! Demon's Herald {B}
//! Creature — Human Wizard, 1/1
//!
//! {2}{B}, {T}, Sacrifice a blue creature, a black creature, and a red creature: Search your
//! library for a card named Prince of Thralls, put it onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DemonsHerald
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{B}"),
        &[
            CostPart::TAP,
            CostPart::sacrifice_one_of_each(&[
                Filter::All(&[creature(), Filter::Colors(Colors::BLUE)]),
                Filter::All(&[creature(), Filter::Colors(Colors::BLACK)]),
                Filter::All(&[creature(), Filter::Colors(Colors::RED)]),
            ]),
        ],
    ))
    .effect(&search(
        you(),
        Filter::Named("Prince of Thralls"),
        Found::OntoBattlefield,
    ))])
    .card();
