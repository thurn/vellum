// Generated from the card store by `just card header`: notes go below the end marker.
//! Giant's Skewer {1}{B}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+1.
//! Whenever equipped creature deals combat damage to a creature, create a Food token. (It's an
//! artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
//! Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Phase draft 9ba865f7f1e4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::FOOD;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::GiantsSkewer
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 1)],
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Combat,
            DealtTo::Permanent(&creature()),
        ))
        .effect(&create_tokens(you(), &FOOD, 1)),
        Ability::equip(mana("{3}")),
    ])
    .card()
    .creating(&[&FOOD]);
