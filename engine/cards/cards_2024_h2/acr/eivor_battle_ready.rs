// Generated from the card store by `just card header`: notes go below the end marker.
//! Eivor, Battle-Ready {3}{R}{W}
//! Legendary Creature — Human Assassin Warrior, 5/5
//!
//! Vigilance (Attacking doesn't cause this creature to tap.)
//! Haste (This creature can attack as soon as it comes under your control.)
//! Whenever Eivor attacks, it deals damage equal to the number of Equipment you control to each
//! opponent.
// End of the generated card header.
// Phase draft 3d520c6eba8f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EivorBattleReady
    .keywords(Keywords::HASTE.union(Keywords::VIGILANCE))
    .abilities(&[whenever_attacks(&Effect::DealDamage {
        to: Recipients::Players(each_opponent()),
        amount: Amount::Count(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Equipment),
            Filter::Whose(&Players::You),
        ]))),
    })])
    .card();
