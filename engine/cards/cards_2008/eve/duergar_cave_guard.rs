// Generated from the card store by `just card header`: notes go below the end marker.
//! Duergar Cave-Guard {3}{R}
//! Creature — Dwarf Warrior, 1/3
//!
//! Wither (This deals damage to creatures in the form of -1/-1 counters.)
//! {R/W}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Phase draft ded0636c6286: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DuergarCaveGuard
    .keywords(Keywords::WITHER)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{R/W}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
