// Generated from the card store by `just card header`: notes go below the end marker.
//! Tymora's Invoker {1}{U}
//! Creature — Orc Rogue, 1/3
//!
//! Sleight of Hand — {8}: Draw two cards.
// End of the generated card header.
// Provisional (unread 68026f2b12f4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TymorasInvoker
    .abilities(&[Ability::activated(Cost::mana(mana("{8}"))).effect(&draw(you(), 2))])
    .flavor_words(&[FlavorWord::new(0, "Sleight of Hand")])
    .card();
