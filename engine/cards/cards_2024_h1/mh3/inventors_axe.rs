// Generated from the card store by `just card header`: notes go below the end marker.
//! Inventor's Axe {R}
//! Artifact — Equipment
//!
//! Flash
//! When this Equipment enters, you get {E}{E} (two energy counters).
//! When this Equipment enters, attach it to target creature you control.
//! Equipped creature gets +2/+0.
//! Equip—Pay {E}{E}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InventorsAxe
    .keywords(Keywords::FLASH)
    .abilities(&[
        when_enters(&add_player_counters(you(), CounterKind::Energy, 2)),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&attach(this(), target())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
        Ability::equip_for(Cost::of_parts(&[CostPart::PayCounters(
            CounterKind::Energy,
            2,
        )])),
    ])
    .card();
