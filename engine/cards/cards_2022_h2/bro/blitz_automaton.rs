// Generated from the card store by `just card header`: notes go below the end marker.
//! Blitz Automaton {7}
//! Artifact Creature — Construct, 6/4
//!
//! Prototype {2}{R} — 3/2 (You may cast this spell with different mana cost, color, and size. It
//! keeps its abilities and types.)
//! Haste
// End of the generated card header.
// Provisional (unread 4ca4f0f52e54, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const FACE: Face = Printed::BlitzAutomaton.keywords(Keywords::HASTE);

pub static CARD: CardDef = card(Card::BlitzAutomaton, &[FACE, FACE.prototyped()]);
