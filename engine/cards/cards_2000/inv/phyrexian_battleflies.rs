// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Battleflies {B}
//! Creature — Phyrexian Insect, 0/1
//!
//! Flying
//! {B}: This creature gets +1/+0 until end of turn. Activate no more than twice each turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianBattleflies
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{B}")))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))
        .activate_twice_each_turn()])
    .card();
