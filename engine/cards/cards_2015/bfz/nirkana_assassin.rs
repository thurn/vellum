// Generated from the card store by `just card header`: notes go below the end marker.
//! Nirkana Assassin {2}{B}
//! Creature — Vampire Assassin Ally, 2/3
//!
//! Whenever you gain life, this creature gains deathtouch until end of turn. (Any amount of damage
//! it deals to a creature is enough to destroy it.)
// End of the generated card header.
// Phase draft 4a7ada40c0a2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NirkanaAssassin
    .abilities(
        &[Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
