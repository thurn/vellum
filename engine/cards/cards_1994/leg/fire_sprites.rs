// Generated from the card store by `just card header`: notes go below the end marker.
//! Fire Sprites {1}{G}
//! Creature — Faerie, 1/1
//!
//! Flying
//! {G}, {T}: Add {R}.
// End of the generated card header.
// Provisional (unread eeb847b99abc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FireSprites
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::mana(
        Cost::of(mana("{G}"), &[CostPart::TAP]),
        ManaSet::one(ManaColor::Red),
    )])
    .card();
