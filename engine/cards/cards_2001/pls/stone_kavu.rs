// Generated from the card store by `just card header`: notes go below the end marker.
//! Stone Kavu {4}{G}
//! Creature — Kavu, 3/3
//!
//! {R}: This creature gets +1/+0 until end of turn.
//! {W}: This creature gets +0/+1 until end of turn.
// End of the generated card header.
// Phase draft 58bdfcfdb34e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StoneKavu
    .abilities(&[
        Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{W}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(0, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
