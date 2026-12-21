// Generated from the card store by `just card header`: notes go below the end marker.
//! Sword of Kaldra {4}
//! Legendary Artifact — Equipment
//!
//! Equipped creature gets +5/+5.
//! Whenever equipped creature deals damage to a creature, exile that creature. (Exile it only if
//! it's still on the battlefield.)
//! Equip {4} ({4}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Phase draft 0fe2de5c3f93: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::SwordOfKaldra
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(5, 5)],
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Any,
            DealtTo::Permanent(&creature()),
        ))
        .effect(&exile(that_card())),
        Ability::equip(mana("{4}")),
    ])
    .card();
