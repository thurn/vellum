// Generated from the card store by `just card header`: notes go below the end marker.
//! Dáin of the Ancient Halls {3}{R}{W}
//! Legendary Creature — Dwarf Noble, 4/5
//!
//! Vigilance, haste
//! Whenever Dáin attacks, he deals damage equal to the number of Dwarves you control to each
//! opponent.
// End of the generated card header.
// Provisional (unread 2ef5756b0daf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DainOfTheAncientHalls
    .keywords(Keywords::HASTE.union(Keywords::VIGILANCE))
    .abilities(&[whenever_attacks(&Effect::DealDamage {
        to: Recipients::Players(each_opponent()),
        amount: Amount::Count(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Dwarf),
            Filter::Whose(&Players::You),
        ]))),
    })])
    .card();
