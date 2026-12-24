// Generated from the card store by `just card header`: notes go below the end marker.
//! Skinwing {4}
//! Artifact — Equipment
//!
//! Living weapon (When this Equipment enters, create a 0/0 black Phyrexian Germ creature token,
//! then attach this to it.)
//! Equipped creature gets +2/+2 and has flying.
//! Equip {6}
// End of the generated card header.
// Provisional (unread 1da741531df8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{PHYREXIAN_GERM, living_weapon};

pub static CARD: CardDef = Printed::Skinwing
    .abilities(&[
        living_weapon(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::FLYING),
            ],
        }),
        Ability::equip(mana("{6}")),
    ])
    .card()
    .creating(&[&PHYREXIAN_GERM]);
