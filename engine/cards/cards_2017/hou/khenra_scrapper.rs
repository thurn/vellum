// Generated from the card store by `just card header`: notes go below the end marker.
//! Khenra Scrapper {2}{R}
//! Creature — Jackal Warrior, 2/3
//!
//! Menace
//! You may exert this creature as it attacks. When you do, it gets +2/+0 until end of turn. (An
//! exerted creature won't untap during your next untap step.)
// End of the generated card header.
// Provisional (unread ba9ea4ad1f15, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KhenraScrapper
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::exert(Some(AbilityIx::new(1))),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
