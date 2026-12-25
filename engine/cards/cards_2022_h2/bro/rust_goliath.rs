// Generated from the card store by `just card header`: notes go below the end marker.
//! Rust Goliath {10}
//! Artifact Creature — Construct, 10/10
//!
//! Prototype {3}{G}{G} — 3/5 (You may cast this spell with different mana cost, color, and size. It
//! keeps its abilities and types.)
//! Reach, trample
// End of the generated card header.
// Provisional (unread a83b8ca27509, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const FACE: Face = Printed::RustGoliath.keywords(Keywords::REACH.union(Keywords::TRAMPLE));

pub static CARD: CardDef = card(Card::RustGoliath, &[FACE, FACE.prototyped()]);
