// Generated from the card store by `just card header`: notes go below the end marker.
//! Fallaji Dragon Engine {8}
//! Artifact Creature — Dragon, 5/5
//!
//! Prototype {2}{R} — 1/3 (You may cast this spell with different mana cost, color, and size. It
//! keeps its abilities and types.)
//! Flying
//! {2}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread ae9be8a0c1d0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static ABILITIES: &[Ability] = &[Ability::activated(Cost::mana(mana("{2}"))).effect(&modify(
    this(),
    &[Modification::ModifyPt(1, 0)],
    Duration::EndOfTurn,
))];
const FACE: Face = Printed::FallajiDragonEngine
    .keywords(Keywords::FLYING)
    .abilities(ABILITIES);

pub static CARD: CardDef = card(Card::FallajiDragonEngine, &[FACE, FACE.prototyped()]);
