// Generated from the card store by `just card header`: notes go below the end marker.
//! Unyaro Bees {G}{G}{G}
//! Creature — Insect, 0/1
//!
//! Flying
//! {G}: This creature gets +1/+1 until end of turn.
//! {3}{G}, Sacrifice this creature: It deals 2 damage to any target.
// End of the generated card header.
// Phase draft 1aca3d4f1d03: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnyaroBees
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{G}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::of(mana("{3}{G}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
    ])
    .card();
