// Generated from the card store by `just card header`: notes go below the end marker.
//! Armory of Iroas {2}
//! Artifact — Equipment
//!
//! Whenever equipped creature attacks, put a +1/+1 counter on it.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread 85d342781aab, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArmoryOfIroas
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Attacks,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&add_counters(that_card(), CounterKind::PlusOne, 1)),
        Ability::equip(mana("{2}")),
    ])
    .card();
