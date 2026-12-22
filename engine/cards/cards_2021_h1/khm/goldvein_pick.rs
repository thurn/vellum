// Generated from the card store by `just card header`: notes go below the end marker.
//! Goldvein Pick {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+1.
//! Whenever equipped creature deals combat damage to a player, create a Treasure token. (It's an
//! artifact with "{T}, Sacrifice this token: Add one mana of any color.")
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Phase draft 7ed6fb946599: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
