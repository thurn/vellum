// Generated from the card store by `just card header`: notes go below the end marker.
//! Seek the Horizon {3}{G}
//! Sorcery
//!
//! Search your library for up to three basic land cards, reveal them, put them into your hand, then
//! shuffle.
// End of the generated card header.
// Phase draft 2e691b908f12: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeekTheHorizon
    .abilities(&[Ability::spell().effect(&Effect::Search {
        player: Players::You,
        filter: Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Supertypes(Supertypes::BASIC),
        ]),
        count: Amount::Fixed(3),
        found: Found::RevealToHand,
    })])
    .card();
