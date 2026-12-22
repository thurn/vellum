// Generated from the card store by `just card header`: notes go below the end marker.
//! Storm God's Oracle {1}{U}{R}
//! Enchantment Creature — Human Shaman, 1/3
//!
//! {1}: This creature gets +1/-1 until end of turn.
//! When this creature dies, it deals 3 damage to any target.
// End of the generated card header.
// Phase draft 56cf8925449d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormGodsOracle
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, -1)],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(3)),
    ])
    .card();
