// Generated from the card store by `just card header`: notes go below the end marker.
//! Sindbad {1}{U}
//! Creature — Human, 1/1
//!
//! {T}: Draw a card and reveal it. If it isn't a land card, discard it.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Sindbad
    .abilities(&[Ability::activated(Cost::TAP).effect(&sequence(&[
        draw(you(), 1),
        reveal(those()),
        if_then(
            Condition::Not(&Condition::CardIs(those(), land())),
            &discard_cards(those()),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
