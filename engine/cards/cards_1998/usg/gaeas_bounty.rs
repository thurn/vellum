// Generated from the card store by `just card header`: notes go below the end marker.
//! Gaea's Bounty {2}{G}
//! Sorcery
//!
//! Search your library for up to two Forest cards, reveal those cards, put them into your hand,
//! then shuffle.
// End of the generated card header.
// Provisional (unread bf6806280d79, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GaeasBounty
    .abilities(&[Ability::spell().effect(&Effect::Search {
        player: Players::You,
        filter: Filter::Subtype(Subtype::Forest),
        count: Amount::Fixed(2),
        found: Found::RevealToHand,
    })])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();
