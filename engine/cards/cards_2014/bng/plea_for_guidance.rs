// Generated from the card store by `just card header`: notes go below the end marker.
//! Plea for Guidance {5}{W}
//! Sorcery
//!
//! Search your library for up to two enchantment cards, reveal them, put them into your hand, then
//! shuffle.
// End of the generated card header.
// Provisional (unread bc2eef2feb85, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PleaForGuidance
    .abilities(&[Ability::spell().effect(&Effect::Search {
        player: Players::You,
        filter: Filter::Types(Types::ENCHANTMENT),
        count: Amount::Fixed(2),
        found: Found::RevealToHand,
    })])
    .card();
