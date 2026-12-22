// Generated from the card store by `just card header`: notes go below the end marker.
//! Djinn of Fool's Fall {4}{U}
//! Creature — Djinn, 4/3
//!
//! Flying
//! Plot {3}{U} (You may pay {3}{U} and exile this card from your hand. Cast it as a sorcery on a
//! later turn without paying its mana cost. Plot only as a sorcery.)
// End of the generated card header.
// Phase draft 3d9ef52a4e88: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DjinnOfFoolsFall
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::plot(mana("{3}{U}"))])
    .card();
