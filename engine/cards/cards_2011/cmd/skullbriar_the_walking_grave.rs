// Generated from the card store by `just card header`: notes go below the end marker.
//! Skullbriar, the Walking Grave {B}{G}
//! Legendary Creature — Zombie Elemental, 1/1
//!
//! Haste
//! Whenever Skullbriar deals combat damage to a player, put a +1/+1 counter on it.
//! Counters remain on Skullbriar as it moves to any zone other than a player's hand or library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkullbriarTheWalkingGrave
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
        Ability::retain_counters_except(ZoneSet::HAND.union(ZoneSet::LIBRARY)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
