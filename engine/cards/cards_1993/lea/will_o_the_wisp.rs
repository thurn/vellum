// Generated from the card store by `just card header`: notes go below the end marker.
//! Will-o'-the-Wisp {B}
//! Creature — Spirit, 0/1
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! {B}: Regenerate this creature. (The next time this creature would be destroyed this turn,
//! instead tap it, remove it from combat, and heal all damage on it.)
// End of the generated card header.
// Provisional (unread 0fbf82bff22b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WillOTheWisp
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{B}"))).effect(&regenerate(this()))])
    .card();
