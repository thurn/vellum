// Generated from the card store by `just card header`: notes go below the end marker.
//! Mire Boa {1}{G}
//! Creature — Snake, 2/1
//!
//! Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
//! {G}: Regenerate this creature. (The next time this creature would be destroyed this turn,
//! instead tap it, remove it from combat, and heal all damage on it.)
// End of the generated card header.
// Phase draft 1fea4f5f1e18: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MireBoa
    .keywords(Keywords::SWAMPWALK)
    .abilities(&[Ability::activated(Cost::mana(mana("{G}"))).effect(&regenerate(this()))])
    .card();
