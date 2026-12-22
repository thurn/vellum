// Generated from the card store by `just card header`: notes go below the end marker.
//! Sickleslicer {3}
//! Artifact — Equipment
//!
//! Living weapon (When this Equipment enters, create a 0/0 black Phyrexian Germ creature token,
//! then attach this to it.)
//! Equipped creature gets +2/+2.
//! Equip {4}
// End of the generated card header.
// Phase draft 3d7b093c272f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::{PHYREXIAN_GERM, living_weapon};

pub static CARD: CardDef = Printed::Sickleslicer
    .abilities(&[
        living_weapon(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::equip(mana("{4}")),
    ])
    .card()
    .creating(&[&PHYREXIAN_GERM]);
