// Generated from the card store by `just card header`: notes go below the end marker.
//! Llanowar Dead {B}{G}
//! Creature — Zombie Elf, 2/2
//!
//! {T}: Add {B}.
// End of the generated card header.
// Provisional (unread df75c10feecd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LlanowarDead
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Black))])
    .card();
