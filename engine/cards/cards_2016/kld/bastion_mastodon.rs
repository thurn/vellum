// Generated from the card store by `just card header`: notes go below the end marker.
//! Bastion Mastodon {5}
//! Artifact Creature — Elephant, 4/5
//!
//! {W}: This creature gains vigilance until end of turn.
// End of the generated card header.
// Phase draft 81f39fe77ae1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BastionMastodon
    .abilities(
        &[Ability::activated(Cost::mana(mana("{W}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::VIGILANCE)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
