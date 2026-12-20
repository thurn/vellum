// Generated from the card store by `just card header`: notes go below the end marker.
//! Kavu Glider {2}{R}
//! Creature — Kavu, 2/1
//!
//! {W}: This creature gets +0/+1 until end of turn.
//! {U}: This creature gains flying until end of turn.
// End of the generated card header.
// Phase draft 85fbce555dce: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KavuGlider
    .abilities(&[
        Ability::activated(Cost::mana(mana("{W}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(0, 1)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{U}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
