// Generated from the card store by `just card header`: notes go below the end marker.
//! Elven Farsight {G}
//! Sorcery
//!
//! Scry 3, then you may reveal the top card of your library. If a creature card is revealed this
//! way, draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElvenFarsight
    .abilities(&[Ability::spell().effect(&sequence(&[
        scry(you(), 3),
        may(you(), &reveal(top_of_library(&you(), 1))),
        if_then(
            Condition::Is(those(), Filter::Types(Types::CREATURE)),
            &draw(you(), 1),
        ),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then, Join::Stop])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
