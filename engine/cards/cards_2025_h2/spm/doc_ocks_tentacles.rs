// Generated from the card store by `just card header`: notes go below the end marker.
//! Doc Ock's Tentacles {1}
//! Artifact — Equipment
//!
//! Whenever a creature you control with mana value 5 or greater enters, you may attach this
//! Equipment to it.
//! Equipped creature gets +4/+4.
//! Equip {5}
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::DocOcksTentacles
    .abilities(&[
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            Subject::A(Filter::All(&[creature(), yours(), mana_value_at_least(5)])),
        ))
        .effect(&may(you(), &attach(this(), Objects::TriggeredOn))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(4, 4)],
        }),
        Ability::equip(mana("{5}")),
    ])
    .card();
