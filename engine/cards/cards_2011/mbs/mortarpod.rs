// Generated from the card store by `just card header`: notes go below the end marker.
//! Mortarpod {2}
//! Artifact — Equipment
//!
//! Living weapon (When this Equipment enters, create a 0/0 black Phyrexian Germ creature token,
//! then attach this to it.)
//! Equipped creature gets +0/+1 and has "Sacrifice this creature: This creature deals 1 damage to
//! any target."
//! Equip {2}
// End of the generated card header.
// Provisional (unread b268c3f36e77, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{PHYREXIAN_GERM, living_weapon};

pub static CARD: CardDef = Printed::Mortarpod
    .abilities(&[
        living_weapon(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(0, 1), Modification::grant(0)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .wordings(&[Wording::of(1).refers(&[(2, Reference::Name)])])
    .grants(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card()
    .creating(&[&PHYREXIAN_GERM]);
