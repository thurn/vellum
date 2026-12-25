// Generated from the card store by `just card header`: notes go below the end marker.
//! Ringsight {1}{U}{B}
//! Sorcery
//!
//! The Ring tempts you. Search your library for a card that shares a color with a legendary
//! creature you control, reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_LEGEND: Filter = Filter::All(&[
    creature(),
    Filter::Supertypes(Supertypes::LEGENDARY),
    yours(),
]);

pub static CARD: CardDef = Printed::Ringsight
    .abilities(&[Ability::spell().effect(&sequence(&[
        ring_tempts(you()),
        search(
            you(),
            Filter::SharesColorWith(&YOUR_LEGEND),
            Found::RevealToHand,
        ),
    ]))])
    .card()
    .creating(&crate::designations::RING_LEVELS);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
