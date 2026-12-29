// Generated from the card store by `just card header`: notes go below the end marker.
//! Oreskos Explorer {1}{W}
//! Creature — Cat Scout, 2/2
//!
//! When this creature enters, search your library for up to X Plains cards, where X is the number
//! of players who control more lands than you. Reveal those cards, put them into your hand, then
//! shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LANDS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::OreskosExplorer
    .abilities(&[when_enters(&Effect::Search {
        player: you(),
        filter: Filter::Subtype(Subtype::Plains),
        count: Amount::PlayersWithMore(Players::EachPlayer, &LANDS),
        found: Found::RevealToHand,
    })])
    .card();
