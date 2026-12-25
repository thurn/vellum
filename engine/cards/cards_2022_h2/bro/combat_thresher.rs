// Generated from the card store by `just card header`: notes go below the end marker.
//! Combat Thresher {7}
//! Artifact Creature — Construct, 3/3
//!
//! Prototype {2}{W} — 1/1 (You may cast this spell with different mana cost, color, and size. It
//! keeps its abilities and types.)
//! Double strike
//! When this creature enters, draw a card.
// End of the generated card header.
// Provisional (unread 0d6709f5d4d3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static ABILITIES: &[Ability] = &[when_enters(&draw(you(), 1))];
const FACE: Face = Printed::CombatThresher
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(ABILITIES);

pub static CARD: CardDef = card(Card::CombatThresher, &[FACE, FACE.prototyped()]);
