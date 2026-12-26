// Generated from the card store by `just card header`: notes go below the end marker.
//! Enormous Energy Blade {2}{B}
//! Artifact — Equipment
//!
//! Equipped creature gets +4/+0.
//! Whenever this Equipment becomes attached to a creature, tap that creature.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const ATTACHES: Trigger = Trigger::becomes_attached(Subject::This, &CREATURE);
const CREATURE: Filter = creature();

pub static CARD: CardDef = Printed::EnormousEnergyBlade
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(4, 0)],
        }),
        Ability::triggered(&ATTACHES)
            .effect(&Effect::Tap(Objects::TriggeredOn)),
        Ability::equip(mana("{2}")),
    ])
    .card();
