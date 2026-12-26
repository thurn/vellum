// Generated from the card store by `just card header`: notes go below the end marker.
//! Academy Manufactor {3}
//! Artifact Creature — Assembly-Worker, 1/3
//!
//! If you would create a Clue, Food, or Treasure token, instead create one of each.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{CLUE, FOOD, TREASURE};
use vellum_card::AddedToken;

pub static CARD: CardDef = Printed::AcademyManufactor
    .abilities(
        &[Ability::replacing(&Replacement::tokens_become_one_of_each(
            &[Subtype::Clue, Subtype::Food, Subtype::Treasure],
            &[AddedToken(&CLUE), AddedToken(&FOOD), AddedToken(&TREASURE)],
        ))],
    )
    .card()
    .creating(&[&CLUE, &FOOD, &TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MANUFACTOR: &str = Card::AcademyManufactor;
    const INSPECTOR: &str = Card::ThrabenInspector;

    pub const SCENARIOS: &[Scenario] = &[
        // Investigating creates one Clue, so one of each is created instead.
        Scenario::new("Academy Manufactor turns a Clue into a Clue, a Food and a Treasure")
            .interaction(&[INSPECTOR])
            .battlefield(P0, &[MANUFACTOR, Card::Plains])
            .hand(P0, &[INSPECTOR])
            .actions(&[
                ME.casts(INSPECTOR),
                Resolve,
                Resolve,
                ME.controls("Clue Token", 1),
                ME.controls("Food Token", 1),
                ME.controls("Treasure Token", 1),
            ]),
    ];
}
