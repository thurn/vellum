// Generated from the card store by `just card header`: notes go below the end marker.
//! Steadfast Sentinel {3}{W}
//! Creature — Human Cleric, 2/3
//!
//! Vigilance
//! Eternalize {4}{W}{W} ({4}{W}{W}, Exile this card from your graveyard: Create a token that's a
//! copy of it, except it's a 4/4 black Zombie Human Cleric with no mana cost. Eternalize only as a
//! sorcery.)
// End of the generated card header.
// Phase draft 5004db9962f9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SteadfastSentinel
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::eternalize(mana("{4}{W}{W}"), 0)])
    .excepts(&[ETERNALIZED])
    .card();
