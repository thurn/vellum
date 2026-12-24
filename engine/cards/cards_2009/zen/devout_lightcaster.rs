// Generated from the card store by `just card header`: notes go below the end marker.
//! Devout Lightcaster {W}{W}{W}
//! Creature — Kor Cleric, 2/2
//!
//! Protection from black
//! When this creature enters, exile target black permanent.
// End of the generated card header.
// Phase draft c96e02222f2b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DevoutLightcaster
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::BLACK,
            ))],
        }),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Colors(Colors::BLACK),
            ))
            .effect(&exile(target())),
    ])
    .card();
