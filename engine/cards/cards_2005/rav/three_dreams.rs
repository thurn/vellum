// Generated from the card store by `just card header`: notes go below the end marker.
//! Three Dreams {4}{W}
//! Sorcery
//!
//! Search your library for up to three Aura cards with different names, reveal them, put them into
//! your hand, then shuffle.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThreeDreams
    .abilities(&[Ability::spell().effect(&Effect::Search {
        player: you(),
        filter: Filter::Subtype(Subtype::Aura),
        count: Amount::Fixed(3),
        found: Found::DifferentNamesRevealToHand,
    })])
    .card();
