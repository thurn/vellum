// Generated from the card store by `just card header`: notes go below the end marker.
//! Specter's Shroud {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+0.
//! Whenever equipped creature deals combat damage to a player, that player discards a card.
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Phase draft 91b833894894: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::SpectersShroud
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&discard(that_player(), 1)),
        Ability::equip(mana("{1}")),
    ])
    .card();
