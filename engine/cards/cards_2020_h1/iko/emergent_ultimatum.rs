// Generated from the card store by `just card header`: notes go below the end marker.
//! Emergent Ultimatum {B}{B}{G}{G}{G}{U}{U}
//! Sorcery
//!
//! Search your library for up to three monocolored cards with different names and exile them. An
//! opponent chooses one of those cards. Shuffle that card into your library. You may cast the other
//! cards without paying their mana costs. Exile Emergent Ultimatum.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Monocolored cards": of exactly one color ([CR 105.2a]).
///
/// [CR 105.2a]: https://yawgatog.com/resources/magic-rules/#R1052a
const MONOCOLORED: Filter = Filter::All(&[Filter::Colored, Filter::Not(&Filter::Multicolored)]);

/// "Search your library for up to three monocolored cards with different names and exile
/// them. An opponent chooses one of those cards. Shuffle that card into your library."
const SEARCH: Effect = Effect::Search {
    player: Players::You,
    filter: MONOCOLORED,
    count: Amount::Fixed(3),
    found: Found::DifferentNamesExileOpponentShuffles { to_library: 1 },
};

pub static CARD: CardDef = Printed::EmergentUltimatum
    .abilities(&[Ability::spell().effect(&sequence(&[
        SEARCH,
        may_cast_up_to_free(you(), those(), 2),
        exile(this()),
    ]))])
    .card();
