// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragoon's Lance {1}{W}
//! Artifact — Equipment
//!
//! Job select (When this Equipment enters, create a 1/1 colorless Hero creature token, then attach
//! this to it.)
//! Equipped creature gets +1/+0 and is a Knight in addition to its other types.
//! During your turn, equipped creature has flying.
//! Gae Bolg — Equip {4}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{HERO, job_select};

pub static CARD: CardDef = Printed::DragoonsLance
    .abilities(&[
        job_select(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::AddSubtype(Subtype::Knight),
            ],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
        Ability::equip(mana("{4}")),
    ])
    .flavor_words(&[FlavorWord::new(3, "Gae Bolg")])
    .card()
    .creating(&[&HERO]);
