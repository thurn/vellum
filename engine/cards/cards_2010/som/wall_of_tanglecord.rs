// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Tanglecord {2}
//! Artifact Creature — Wall, 0/6
//!
//! Defender
//! {G}: This creature gains reach until end of turn. (It can block creatures with flying.)
// End of the generated card header.
// Phase draft 3b5fc1a349ad: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WallOfTanglecord
    .keywords(Keywords::DEFENDER)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{G}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::REACH)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
