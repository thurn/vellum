// Generated from the card store by `just card header`: notes go below the end marker.
//! Laboratory Maniac {2}{U}
//! Creature — Human Wizard, 2/2
//!
//! If you would draw a card while your library has no cards in it, you win the game instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LIBRARY_IS_EMPTY: Condition = Condition::Compare(
    Amount::Count(&Objects::All {
        zone: Zone::Library,
        filter: yours(),
    }),
    Comparison::Equal,
    Amount::Fixed(0),
);

pub static CARD: CardDef = Printed::LaboratoryManiac
    .abilities(&[Ability::replacing(&Replacement::draws(Players::You))
        .only_if(&LIBRARY_IS_EMPTY)
        .effect(&win_game(you()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
