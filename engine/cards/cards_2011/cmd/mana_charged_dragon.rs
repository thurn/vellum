// Generated from the card store by `just card header`: notes go below the end marker.
//! Mana-Charged Dragon {4}{R}{R}
//! Creature — Dragon, 5/5
//!
//! Flying, trample
//! Join forces — Whenever this creature attacks or blocks, each player starting with you may pay
//! any amount of mana. This creature gets +X/+0 until end of turn, where X is the total amount of
//! mana paid this way.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ManaChargedDragon
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&const { Trigger::ATTACKS.also(&Trigger::BLOCKS) }).effect(
            &Effect::join_mana(&modify(
                this(),
                &[Modification::plus_pt_by(
                    &Amount::ThatMany,
                    &Amount::Fixed(0),
                )],
                Duration::EndOfTurn,
            )),
        ),
    ])
    .card();
