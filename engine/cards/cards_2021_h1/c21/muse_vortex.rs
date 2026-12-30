// Generated from the card store by `just card header`: notes go below the end marker.
//! Muse Vortex {X}{U}{U}
//! Sorcery
//!
//! Exile the top X cards of your library. You may cast an instant or sorcery spell with mana value
//! X or less from among them without paying its mana cost. Then put the exiled instant and sorcery
//! cards that weren't cast this way into your hand and the rest on the bottom of your library in a
//! random order.
// End of the generated card header.

use crate::prelude::*;

const EXILED: Objects = Objects::ExiledThisWay;

pub static CARD: CardDef = Printed::MuseVortex
    .abilities(&[Ability::spell().effect(&sequence(&[
        exile(top_of_library_amount(&Players::You, &Amount::X)),
        may_cast_free(
            you(),
            matching(
                &EXILED,
                Filter::All(&[instant_or_sorcery(), mana_value_at_most_x()]),
            ),
        ),
        return_to_hand(matching(&EXILED, instant_or_sorcery())),
        put_into_library(EXILED, LibraryPosition::BottomRandom),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
