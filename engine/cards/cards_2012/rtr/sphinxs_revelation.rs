// Generated from the card store by `just card header`: notes go below the end marker.
//! Sphinx's Revelation {X}{W}{U}{U}
//! Instant
//!
//! You gain X life and draw X cards.
// End of the generated card header.
// Provisional (unread 53306f48c1d2, rulings, ui): `just set debt` says what is left to settle.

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
