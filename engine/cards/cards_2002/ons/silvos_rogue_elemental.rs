// Generated from the card store by `just card header`: notes go below the end marker.
//! Silvos, Rogue Elemental {3}{G}{G}{G}
//! Legendary Creature — Elemental, 8/5
//!
//! Trample
//! {G}: Regenerate Silvos.
// End of the generated card header.
// Provisional (unread c13c1b93f44b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilvosRogueElemental
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::activated(Cost::mana(mana("{G}"))).effect(&regenerate(this()))])
    .card();
