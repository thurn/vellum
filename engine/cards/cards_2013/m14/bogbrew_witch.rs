// Generated from the card store by `just card header`: notes go below the end marker.
//! Bogbrew Witch {3}{B}
//! Creature — Human Wizard, 1/3
//!
//! {2}, {T}: Search your library for a card named Festering Newt or Bubbling Cauldron, put it onto
//! the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BogbrewWitch
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).effect(&search(
            you(),
            Filter::AnyOf(&[
                Filter::Named("Festering Newt"),
                Filter::Named("Bubbling Cauldron"),
            ]),
            Found::OntoBattlefieldTapped,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
