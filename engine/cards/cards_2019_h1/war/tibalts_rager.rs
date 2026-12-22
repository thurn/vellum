// Generated from the card store by `just card header`: notes go below the end marker.
//! Tibalt's Rager {1}{R}
//! Creature — Devil, 1/2
//!
//! When this creature dies, it deals 1 damage to any target.
//! {1}{R}: This creature gets +2/+0 until end of turn.
// End of the generated card header.
// Phase draft 73b675ed3bdb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TibaltsRager
    .abilities(&[
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
        Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
