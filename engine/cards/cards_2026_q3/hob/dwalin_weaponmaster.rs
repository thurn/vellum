// Generated from the card store by `just card header`: notes go below the end marker.
//! Dwalin, Weaponmaster {1}{R/W}
//! Legendary Creature — Dwarf Warrior, 2/1
//!
//! First strike
//! Whenever Dwalin enters or attacks, put a hone counter on each Equipment you control. (Each hone
//! counter on an Equipment grants +1/+0 to equipped creature.)
// End of the generated card header.
// Provisional (unread ec8cd02aafca, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = add_counters(
    permanents(Filter::All(&[
        Filter::Subtype(Subtype::Equipment),
        Filter::Whose(&Players::You),
    ])),
    CounterKind::Hone,
    1,
);

pub static CARD: CardDef = Printed::DwalinWeaponmaster
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        when_enters(&PAIRED_EFFECT_0),
        whenever_attacks(&PAIRED_EFFECT_0).in_paragraph_before(),
    ])
    .card();
