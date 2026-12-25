// Generated from the card store by `just card header`: notes go below the end marker.
//! Goring Warplow {6}
//! Artifact Creature — Construct, 5/4
//!
//! Prototype {1}{B} — 1/1 (You may cast this spell with different mana cost, color, and size. It
//! keeps its abilities and types.)
//! Deathtouch
// End of the generated card header.
// Provisional (unread e43912d23384, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const FACE: Face = Printed::GoringWarplow.keywords(Keywords::DEATHTOUCH);

pub static CARD: CardDef = card(Card::GoringWarplow, &[FACE, FACE.prototyped()]);
