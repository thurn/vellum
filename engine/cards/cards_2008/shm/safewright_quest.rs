// Generated from the card store by `just card header`: notes go below the end marker.
//! Safewright Quest {G/W}
//! Sorcery
//!
//! Search your library for a Forest or Plains card, reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Phase draft 9445c59da2c8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SafewrightQuest
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Forest),
            Filter::Subtype(Subtype::Plains),
        ]),
        Found::RevealToHand,
    ))])
    .card();
