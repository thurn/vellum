// Generated from the card store by `just card header`: notes go below the end marker.
//! Proven Combatant {U}
//! Creature — Human Warrior, 1/1
//!
//! Eternalize {4}{U}{U} ({4}{U}{U}, Exile this card from your graveyard: Create a token that's a
//! copy of it, except it's a 4/4 black Zombie Human Warrior with no mana cost. Eternalize only as a
//! sorcery.)
// End of the generated card header.
// Phase draft caef8301ce26: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ProvenCombatant
    .abilities(&[Ability::eternalize(mana("{4}{U}{U}"), 0)])
    .excepts(&[ETERNALIZED])
    .card();
