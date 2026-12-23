// Generated from the card store by `just card header`: notes go below the end marker.
//! Samurai's Katana {2}{R}
//! Artifact — Equipment
//!
//! Job select (When this Equipment enters, create a 1/1 colorless Hero creature token, then attach
//! this to it.)
//! Equipped creature gets +2/+2, has trample and haste, and is a Samurai in addition to its other
//! types.
//! Murasame — Equip {5}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{HERO, job_select};

pub static CARD: CardDef = Printed::SamuraisKatana
    .abilities(&[
        job_select(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::TRAMPLE.union(Keywords::HASTE)),
                Modification::AddSubtype(Subtype::Samurai),
            ],
        }),
        Ability::equip(mana("{5}")),
    ])
    .flavor_words(&[FlavorWord::new(2, "Murasame")])
    .card()
    .creating(&[&HERO]);
