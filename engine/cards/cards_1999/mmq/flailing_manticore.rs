// Generated from the card store by `just card header`: notes go below the end marker.
//! Flailing Manticore {3}{R}
//! Creature — Manticore, 3/3
//!
//! Flying, first strike
//! {1}: This creature gets +1/+1 until end of turn. Any player may activate this ability.
//! {1}: This creature gets -1/-1 until end of turn. Any player may activate this ability.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlailingManticore
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::FLYING))
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}")))
            .any_player()
            .effect(&modify(
                this(),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::mana(mana("{1}")))
            .any_player()
            .effect(&modify(
                this(),
                &[Modification::ModifyPt(-1, -1)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
