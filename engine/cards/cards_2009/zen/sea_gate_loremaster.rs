// Generated from the card store by `just card header`: notes go below the end marker.
//! Sea Gate Loremaster {4}{U}
//! Creature — Merfolk Wizard Ally, 1/3
//!
//! {T}: Draw a card for each Ally you control.
// End of the generated card header.
// Phase draft acd12fbb426d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeaGateLoremaster
    .abilities(&[Ability::activated(Cost::TAP).effect(&Effect::Draw {
        player: you(),
        count: Amount::Count(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Ally),
            Filter::Whose(&Players::You),
        ]))),
    })])
    .card();
