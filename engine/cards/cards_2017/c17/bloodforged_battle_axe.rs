// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodforged Battle-Axe {1}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+0.
//! Whenever equipped creature deals combat damage to a player, create a token that's a copy of this
//! Equipment.
//! Equip {2}
// End of the generated card header.
// Phase draft 28777eec92a8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::BloodforgedBattleAxe
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&create_copy(you(), this())),
        Ability::equip(mana("{2}")),
    ])
    .card();
