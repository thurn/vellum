// Generated from the card store by `just card header`: notes go below the end marker.
//! Vampire Bats {B}
//! Creature — Bat, 0/1
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! {B}: This creature gets +1/+0 until end of turn. Activate no more than twice each turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VampireBats
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{B}")))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))
        .activate_twice_each_turn()])
    .card();
