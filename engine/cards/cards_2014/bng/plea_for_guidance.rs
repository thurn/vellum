// Generated from the card store by `just card header`: notes go below the end marker.
//! Plea for Guidance {5}{W}
//! Sorcery
//!
//! Search your library for up to two enchantment cards, reveal them, put them into your hand, then
//! shuffle.
// End of the generated card header.
// Phase draft bc2eef2feb85: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PleaForGuidance
    .abilities(&[Ability::spell().effect(&Effect::Search {
        player: Players::You,
        filter: Filter::Types(Types::ENCHANTMENT),
        count: Amount::Fixed(2),
        found: Found::RevealToHand,
    })])
    .card();
