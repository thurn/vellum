// Generated from the card store by `just card header`: notes go below the end marker.
//! Corpse Blockade {2}{B}
//! Creature — Zombie, 1/4
//!
//! Defender
//! Sacrifice another creature: This creature gains deathtouch until end of turn.
// End of the generated card header.
// Phase draft 4ed5deedfca6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CorpseBlockade
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice_another(
            Filter::Types(Types::CREATURE),
        )]))
        .effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
