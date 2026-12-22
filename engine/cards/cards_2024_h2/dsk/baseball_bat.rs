// Generated from the card store by `just card header`: notes go below the end marker.
//! Baseball Bat {G}{W}
//! Artifact — Equipment
//!
//! When this Equipment enters, attach it to target creature you control.
//! Equipped creature gets +1/+1.
//! Whenever equipped creature attacks, tap up to one target creature.
//! Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::BaseballBat
    .abilities(&[
        when_enters(&attach(this(), target()))
            .target(&TargetSpec::permanent(creature_you_control())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&Trigger::of(TriggerEvent::Attacks, Subject::AttachedTo))
            .target(&TargetSpec::up_to_one(TargetKind::Permanent, creature()))
            .effect(&Effect::Tap(target())),
        Ability::equip(mana("{3}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
