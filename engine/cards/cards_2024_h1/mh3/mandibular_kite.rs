// Generated from the card store by `just card header`: notes go below the end marker.
//! Mandibular Kite {W}
//! Artifact — Equipment
//!
//! Living weapon (When this Equipment enters, create a 0/0 black Phyrexian Germ creature token,
//! then attach this to it.)
//! Equipped creature gets +1/+1 and has flying.
//! Equip {3}{W}
// End of the generated card header.
// Provisional (unread 0264277548bf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{PHYREXIAN_GERM, living_weapon};

pub static CARD: CardDef = Printed::MandibularKite
    .abilities(&[
        living_weapon(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::FLYING),
            ],
        }),
        Ability::equip(mana("{3}{W}")),
    ])
    .card()
    .creating(&[&PHYREXIAN_GERM]);
