// Generated from the card store by `just card header`: notes go below the end marker.
//! Joyous Respite {3}{G}
//! Sorcery — Arcane
//!
//! You gain 1 life for each land you control.
// End of the generated card header.
// Phase draft 4f8d4a8e4b74: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
