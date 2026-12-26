// Generated from the card store by `just card header`: notes go below the end marker.
//! Dig Up {G}
//! Sorcery
//!
//! Cleave {1}{B}{B}{G} (You may cast this spell for its cleave cost. If you do, remove the words in
//! square brackets.)
//! Search your library for a [basic land] card, [reveal it,] put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BASIC_LAND: Filter = Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Supertypes(Supertypes::BASIC),
]);

pub static CARD: CardDef = Printed::DigUp
    .abilities(&[
        Ability::spell().effect(&search(you(), BASIC_LAND, Found::RevealToHand)),
        Ability::spell().effect(&search(you(), Filter::Any, Found::ToHand)),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .casting(&[CastingOption::cleave(mana("{1}{B}{B}{G}"), 1)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
