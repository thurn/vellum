// Generated from the card store by `just card header`: notes go below the end marker.
//! Fire Sprites {1}{G}
//! Creature — Faerie, 1/1
//!
//! Flying
//! {G}, {T}: Add {R}.
// End of the generated card header.
// Phase draft eeb847b99abc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FireSprites
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::mana(
        Cost::of(mana("{G}"), &[CostPart::TAP]),
        ManaSet::one(ManaColor::Red),
    )])
    .card();
