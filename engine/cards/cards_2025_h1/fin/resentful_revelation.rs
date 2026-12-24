// Generated from the card store by `just card header`: notes go below the end marker.
//! Resentful Revelation {1}{B}
//! Sorcery
//!
//! Look at the top three cards of your library. Put one of them into your hand and the rest into
//! your graveyard.
//! Flashback {6}{B} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ResentfulRevelation
    .abilities(&[Ability::spell().effect(&dig_choose(
        you(),
        3,
        &Choose {
            count: 1,
            up_to: false,
            filter: Filter::Any,
            to: PutTo::Hand { reveal: false },
            different: None,
        },
        LibraryRest::Graveyard,
    ))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{6}{B}"),
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
