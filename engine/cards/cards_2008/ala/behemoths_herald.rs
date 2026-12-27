// Generated from the card store by `just card header`: notes go below the end marker.
//! Behemoth's Herald {G}
//! Creature — Elf Shaman, 1/1
//!
//! {2}{G}, {T}, Sacrifice a red creature, a green creature, and a white creature: Search your
//! library for a card named Godsire, put it onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BehemothsHerald
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{G}"),
        &[
            CostPart::TAP,
            CostPart::sacrifice_one_of_each(&[
                Filter::All(&[creature(), Filter::Colors(Colors::RED)]),
                Filter::All(&[creature(), Filter::Colors(Colors::GREEN)]),
                Filter::All(&[creature(), Filter::Colors(Colors::WHITE)]),
            ]),
        ],
    ))
    .effect(&search(
        you(),
        Filter::Named("Godsire"),
        Found::OntoBattlefield,
    ))])
    .card();
