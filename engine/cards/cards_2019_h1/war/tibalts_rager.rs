// Generated from the card store by `just card header`: notes go below the end marker.
//! Tibalt's Rager {1}{R}
//! Creature — Devil, 1/2
//!
//! When this creature dies, it deals 1 damage to any target.
//! {1}{R}: This creature gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 73b675ed3bdb, rulings, ui): `just set debt` says what is left to settle.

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
