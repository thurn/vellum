// Generated from the card store by `just card header`: notes go below the end marker.
//! Joyous Respite {3}{G}
//! Sorcery — Arcane
//!
//! You gain 1 life for each land you control.
// End of the generated card header.
// Provisional (unread 4f8d4a8e4b74, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JoyousRespite
    .abilities(&[Ability::spell().effect(&Effect::GainLife {
        player: you(),
        amount: Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::You),
        ]))),
    })])
    .card();
