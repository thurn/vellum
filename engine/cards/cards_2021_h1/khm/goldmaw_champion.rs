// Generated from the card store by `just card header`: notes go below the end marker.
//! Goldmaw Champion {2}{W}
//! Creature — Dwarf Warrior, 2/3
//!
//! Boast — {1}{W}: Tap target creature. (Activate only if this creature attacked this turn and only
//! once each turn.)
// End of the generated card header.
// Provisional (unread 92337a0a0d8c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoldmawChampion
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{W}")))
        .boast()
        .target(&TargetSpec::creature())
        .effect(&Effect::Tap(target()))])
    .card();
