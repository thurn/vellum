// Generated from the card store by `just card header`: notes go below the end marker.
//! Necropouncer {6}
//! Artifact — Equipment
//!
//! Living weapon (When this Equipment enters, create a 0/0 black Phyrexian Germ creature token,
//! then attach this to it.)
//! Equipped creature gets +3/+1 and has haste.
//! Equip {2}
// End of the generated card header.
// Provisional (unread 9c8732737327, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{PHYREXIAN_GERM, living_weapon};

pub static CARD: CardDef = Printed::Necropouncer
    .abilities(&[
        living_weapon(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(3, 1),
                Modification::AddKeywords(Keywords::HASTE),
            ],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card()
    .creating(&[&PHYREXIAN_GERM]);
