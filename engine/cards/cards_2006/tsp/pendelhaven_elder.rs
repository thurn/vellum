// Generated from the card store by `just card header`: notes go below the end marker.
//! Pendelhaven Elder {1}{G}
//! Creature — Elf Shaman, 1/1
//!
//! {T}: Each 1/1 creature you control gets +1/+2 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PendelhavenElder
    .abilities(&[Ability::activated(Cost::TAP).effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::stat(Stat::Power, Comparison::Equal, StatValue::Number(1)),
            Filter::stat(Stat::Toughness, Comparison::Equal, StatValue::Number(1)),
        ])),
        &[Modification::ModifyPt(1, 2)],
        Duration::EndOfTurn,
    ))])
    .card();
