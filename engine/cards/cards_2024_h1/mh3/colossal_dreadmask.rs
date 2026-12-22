// Generated from the card store by `just card header`: notes go below the end marker.
//! Colossal Dreadmask {4}{G}{G}
//! Artifact — Equipment
//!
//! Living weapon (When this Equipment enters, create a 0/0 black Phyrexian Germ creature token,
//! then attach this to it.)
//! Equipped creature gets +6/+6 and has trample.
//! Equip {3}{G}{G}
// End of the generated card header.
// Phase draft 54e053b52d75: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::{PHYREXIAN_GERM, living_weapon};

pub static CARD: CardDef = Printed::ColossalDreadmask
    .abilities(&[
        living_weapon(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(6, 6),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
        }),
        Ability::equip(mana("{3}{G}{G}")),
    ])
    .card()
    .creating(&[&PHYREXIAN_GERM]);
