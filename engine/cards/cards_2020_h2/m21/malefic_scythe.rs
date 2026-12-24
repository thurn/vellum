// Generated from the card store by `just card header`: notes go below the end marker.
//! Malefic Scythe {1}{B}
//! Artifact — Equipment
//!
//! This Equipment enters with a soul counter on it.
//! Equipped creature gets +1/+1 for each soul counter on this Equipment.
//! Whenever equipped creature dies, put a soul counter on this Equipment.
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Phase draft 4df448976ddc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaleficScythe
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Soul,
            &Amount::Fixed(1),
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Counters(Objects::This, CounterKind::Soul),
                &Amount::Counters(Objects::This, CounterKind::Soul),
                PtSigns::Plus,
            )],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&add_counters(this(), CounterKind::Soul, 1)),
        Ability::equip(mana("{1}")),
    ])
    .card();
