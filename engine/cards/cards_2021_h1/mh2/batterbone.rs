// Generated from the card store by `just card header`: notes go below the end marker.
//! Batterbone {2}
//! Artifact — Equipment
//!
//! Living weapon (When this Equipment enters, create a 0/0 black Phyrexian Germ creature token,
//! then attach this to it.)
//! Equipped creature gets +1/+1 and has vigilance and lifelink.
//! Equip {5}
// End of the generated card header.
// Provisional (unread b230bd020568, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{PHYREXIAN_GERM, living_weapon};

pub static CARD: CardDef = Printed::Batterbone
    .abilities(&[
        living_weapon(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::VIGILANCE.union(Keywords::LIFELINK)),
            ],
        }),
        Ability::equip(mana("{5}")),
    ])
    .card()
    .creating(&[&PHYREXIAN_GERM]);
