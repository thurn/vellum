// Generated from the card store by `just card header`: notes go below the end marker.
//! Gust-Skimmer {2}
//! Artifact Creature — Insect, 2/1
//!
//! {U}: This creature gains flying until end of turn.
// End of the generated card header.
// Phase draft b1a80f645463: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GustSkimmer
    .abilities(
        &[Ability::activated(Cost::mana(mana("{U}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
