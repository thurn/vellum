// Generated from the card store by `just card header`: notes go below the end marker.
//! Morkrut Behemoth {4}{B}
//! Creature — Zombie Giant, 7/6
//!
//! As an additional cost to cast this spell, sacrifice a creature or pay {1}{B}.
//! Menace (This creature can't be blocked except by two or more creatures.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SACRIFICE: CostPart = CostPart::sacrifice(Filter::Types(Types::CREATURE));

pub static CARD: CardDef = Printed::MorkrutBehemoth
    .keywords(Keywords::MENACE)
    .additional_cost(&[CostPart::OneOf(&[
        Cost::part(&SACRIFICE),
        Cost::mana(mana("{1}{B}")),
    ])])
    .card();
