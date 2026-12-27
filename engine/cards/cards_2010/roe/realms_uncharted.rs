// Generated from the card store by `just card header`: notes go below the end marker.
//! Realms Uncharted {2}{G}
//! Instant
//!
//! Search your library for up to four land cards with different names and reveal them. An opponent
//! chooses two of those cards. Put the chosen cards into your graveyard and the rest into your
//! hand. Then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RealmsUncharted
    .abilities(&[Ability::spell().effect(&Effect::Search {
        player: you(),
        filter: land(),
        count: Amount::Fixed(4),
        found: Found::DifferentNamesOpponentSplitRestToHand { to_graveyard: 2 },
    })])
    .card();
