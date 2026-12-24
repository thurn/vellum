// Generated from the card store by `just card header`: notes go below the end marker.
//! Landbind Ritual {3}{W}{W}
//! Sorcery
//!
//! You gain 2 life for each Plains you control.
// End of the generated card header.
// Provisional (unread 6178db7d582b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LandbindRitual
    .abilities(&[Ability::spell().effect(&Effect::GainLife {
        player: you(),
        amount: Amount::Times(
            2,
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Plains),
                Filter::Whose(&Players::You),
            ]))),
        ),
    })])
    .card();
