// Generated from the card store by `just card header`: notes go below the end marker.
//! Ancient Silverback {4}{G}{G}
//! Creature — Ape, 6/5
//!
//! {G}: Regenerate this creature. (The next time this creature would be destroyed this turn,
//! instead tap it, remove it from combat, and heal all damage on it.)
// End of the generated card header.
// Provisional (unread 23218f67b4ae, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AncientSilverback
    .abilities(&[Ability::activated(Cost::mana(mana("{G}"))).effect(&regenerate(this()))])
    .card();
