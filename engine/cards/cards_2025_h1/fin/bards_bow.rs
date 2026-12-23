// Generated from the card store by `just card header`: notes go below the end marker.
//! Bard's Bow {2}{G}
//! Artifact — Equipment
//!
//! Job select (When this Equipment enters, create a 1/1 colorless Hero creature token, then attach
//! this to it.)
//! Equipped creature gets +2/+2, has reach, and is a Bard in addition to its other types.
//! Perseus's Bow — Equip {6} ({6}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{HERO, job_select};

pub static CARD: CardDef = Printed::BardsBow
    .abilities(&[
        job_select(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::REACH),
                Modification::AddSubtype(Subtype::Bard),
            ],
        }),
        Ability::equip(mana("{6}")),
    ])
    .flavor_words(&[FlavorWord::new(2, "Perseus's Bow")])
    .card()
    .creating(&[&HERO]);
