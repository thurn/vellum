// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodforged Battle-Axe {1}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+0.
//! Whenever equipped creature deals combat damage to a player, create a token that's a copy of this
//! Equipment.
//! Equip {2}
// End of the generated card header.
// Provisional (unread 28777eec92a8, rulings, ui): `just set debt` says what is left to settle.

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
