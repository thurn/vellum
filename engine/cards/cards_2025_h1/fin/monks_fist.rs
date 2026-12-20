// Generated from the card store by `just card header`: notes go below the end marker.
//! Monk's Fist {2}
//! Artifact — Equipment
//!
//! Job select (When this Equipment enters, create a 1/1 colorless Hero creature token, then attach
//! this to it.)
//! Equipped creature gets +1/+0 and is a Monk in addition to its other types.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Phase draft 76ec22f8d51f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::{HERO, job_select};

pub static CARD: CardDef = Printed::MonksFist
    .abilities(&[
        job_select(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::AddSubtype(Subtype::Monk),
            ],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card()
    .creating(&[&HERO]);
