// Generated from the card store by `just card header`: notes go below the end marker.
//! Trestle Troll {1}{B}{G}
//! Creature — Troll, 1/4
//!
//! Defender
//! Reach (This creature can block creatures with flying.)
//! {1}{B}{G}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 0e1180452138, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrestleTroll
    .keywords(Keywords::DEFENDER.union(Keywords::REACH))
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{B}{G}"))).effect(&regenerate(this()))])
    .card();
