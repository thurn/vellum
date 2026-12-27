// Generated from the card store by `just card header`: notes go below the end marker.
//! Write into Being {2}{U}
//! Sorcery
//!
//! Look at the top two cards of your library. Manifest one of those cards, then put the other on
//! the top or bottom of your library. (To manifest a card, put it onto the battlefield face down as
//! a 2/2 creature. Turn it face up any time for its mana cost if it's a creature card.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MANIFESTED: Choose = Choose {
    count: 1,
    up_to: false,
    filter: Filter::Any,
    to: PutTo::BattlefieldFaceDown(FaceDownWay::Manifest),
    different: None,
};

pub static CARD: CardDef = Printed::WriteIntoBeing
    .abilities(&[Ability::spell().effect(&dig_choose(
        you(),
        2,
        &MANIFESTED,
        LibraryRest::TopOrBottom,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
