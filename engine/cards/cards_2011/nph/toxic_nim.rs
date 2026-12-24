// Generated from the card store by `just card header`: notes go below the end marker.
//! Toxic Nim {4}{B}{B}
//! Creature — Phyrexian Zombie, 4/1
//!
//! Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in
//! the form of poison counters.)
//! {B}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 06c3e38a84cd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ToxicNim
    .keywords(Keywords::INFECT)
    .abilities(&[Ability::activated(Cost::mana(mana("{B}"))).effect(&regenerate(this()))])
    .card();
