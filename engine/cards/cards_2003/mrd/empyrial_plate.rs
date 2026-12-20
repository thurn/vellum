// Generated from the card store by `just card header`: notes go below the end marker.
//! Empyrial Plate {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+1 for each card in your hand.
//! Equip {2}
// End of the generated card header.
// Phase draft e2e59f534435: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmpyrialPlate
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any)),
                &Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any)),
                PtSigns::Plus,
            )],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();
