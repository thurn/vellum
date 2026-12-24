// Generated from the card store by `just card header`: notes go below the end marker.
//! Goldvein Pick {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+1.
//! Whenever equipped creature deals combat damage to a player, create a Treasure token. (It's an
//! artifact with "{T}, Sacrifice this token: Add one mana of any color.")
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread 7ed6fb946599, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::GoldveinPick
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&create_tokens(you(), &TREASURE, 1)),
        Ability::equip(mana("{1}")),
    ])
    .card()
    .creating(&[&TREASURE]);
