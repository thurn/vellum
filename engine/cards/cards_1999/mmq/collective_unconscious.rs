// Generated from the card store by `just card header`: notes go below the end marker.
//! Collective Unconscious {4}{G}{G}
//! Sorcery
//!
//! Draw a card for each creature you control.
// End of the generated card header.
// Phase draft 49b20e76f03b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CollectiveUnconscious
    .abilities(&[Ability::spell().effect(&Effect::Draw {
        player: you(),
        count: Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
    })])
    .card();
