// Generated from the card store by `just card header`: notes go below the end marker.
//! Adventuring Gear {1}
//! Artifact — Equipment
//!
//! Landfall — Whenever a land you control enters, equipped creature gets +2/+2 until end of turn.
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::AdventuringGear
    .abilities(&[
        Ability::triggered(&TRIGGER_0).landfall().effect(&modify(
            Objects::AttachedTo,
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
        Ability::equip(mana("{1}")),
    ])
    .card();
