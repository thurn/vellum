// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul Summons {1}{W}
//! Sorcery
//!
//! Manifest the top card of your library. (Put it onto the battlefield face down as a 2/2 creature.
//! Turn it face up any time for its mana cost if it's a creature card.)
// End of the generated card header.
// Phase draft 3ba77298dd32: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulSummons
    .abilities(&[Ability::spell().effect(&Effect::manifest_top(&Players::You, 1))])
    .card();
