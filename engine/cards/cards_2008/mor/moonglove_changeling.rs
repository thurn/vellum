// Generated from the card store by `just card header`: notes go below the end marker.
//! Moonglove Changeling {2}{B}
//! Creature — Shapeshifter, 2/2
//!
//! Changeling (This card is every creature type.)
//! {B}: This creature gains deathtouch until end of turn. (Any amount of damage it deals to a
//! creature is enough to destroy that creature.)
// End of the generated card header.
// Phase draft 8f6726ab5bc9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoongloveChangeling
    .keywords(Keywords::CHANGELING)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
