// Generated from the card store by `just card header`: notes go below the end marker.
//! Sphinx's Revelation {X}{W}{U}{U}
//! Instant
//!
//! You gain X life and draw X cards.
// End of the generated card header.
// Phase draft 53306f48c1d2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SphinxsRevelation
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::GainLife {
            player: you(),
            amount: Amount::X,
        },
        Effect::Draw {
            player: you(),
            count: Amount::X,
        },
    ]))])
    .card();
