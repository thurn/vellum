// Generated from the card store by `just card header`: notes go below the end marker.
//! Empyrial Plate {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+1 for each card in your hand.
//! Equip {2}
// End of the generated card header.
// Provisional (unread e2e59f534435, rulings, ui): `just set debt` says what is left to settle.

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
