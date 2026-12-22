// Generated from the card store by `just card header`: notes go below the end marker.
//! Tyrant of Kher Ridges {4}{R}{R}
//! Creature — Dragon, 4/5
//!
//! Flying
//! When this creature enters, it deals 4 damage to any target.
//! {R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Phase draft 235bc0896735: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TyrantOfKherRidges
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(4)),
        Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
