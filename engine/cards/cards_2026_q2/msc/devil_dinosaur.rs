// Generated from the card store by `just card header`: notes go below the end marker.
//! Devil Dinosaur {2}{G}{G}
//! Legendary Creature — Dinosaur, 5/5
//!
//! Trample
//! Other Dinosaurs you control get +1/+1 and have hexproof. (They can't be the targets of spells or
//! abilities your opponents control.)
// End of the generated card header.
// Provisional (unread 4f547d48dad1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DevilDinosaur
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Dinosaur),
        ]))),
        condition: None,
        modifications: &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::HEXPROOF),
        ],
    })])
    .card();
