// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunhome Enforcer {2}{R}{W}
//! Creature — Giant Soldier, 2/4
//!
//! Whenever this creature deals combat damage, you gain that much life.
//! {1}{R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Phase draft 57313caaca06: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunhomeEnforcer
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Carried,
        }),
        Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
