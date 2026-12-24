// Generated from the card store by `just card header`: notes go below the end marker.
//! Elves of Deep Shadow {G}
//! Creature — Elf Druid, 1/1
//!
//! {T}: Add {B}. This creature deals 1 damage to you.
// End of the generated card header.
// Provisional (unread be2ca8860d72, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElvesOfDeepShadow
    .abilities(&[Ability::mana_then(
        Cost::TAP,
        &sequence(&[
            add_mana(you(), ManaSet::one(ManaColor::Black)),
            deal_damage_to(you(), 1),
        ]),
    )])
    .card();
