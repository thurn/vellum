// Generated from the card store by `just card header`: notes go below the end marker.
//! Keep Watch {2}{U}
//! Instant
//!
//! Draw a card for each attacking creature.
// End of the generated card header.
// Phase draft 12fa313dafb7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KeepWatch
    .abilities(&[Ability::spell().effect(&Effect::Draw {
        player: you(),
        count: Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Attacking,
        ]))),
    })])
    .card();
