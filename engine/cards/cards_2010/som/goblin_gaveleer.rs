// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Gaveleer {R}
//! Creature — Goblin Warrior, 1/1
//!
//! Trample
//! This creature gets +2/+0 for each Equipment attached to it.
// End of the generated card header.
// Provisional (unread ad8455090456, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinGaveleer
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::pt_by(
            &Amount::Times(
                2,
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Equipment),
                    Filter::AttachedTo(&Objects::This),
                ]))),
            ),
            &Amount::Fixed(0),
            PtSigns::Plus,
        )],
    })])
    .card();
