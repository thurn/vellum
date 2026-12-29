// Generated from the card store by `just card header`: notes go below the end marker.
//! Deflecting Swat {2}{R}
//! Instant
//!
//! If you control a commander, you may cast this spell without paying its mana cost.
//! You may choose new targets for target spell or ability.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CONTROL_COMMANDER: Condition = exists(&permanents(Filter::All(&[
    Filter::Commander,
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::DeflectingSwat
    .casting(&[CastingOption::Alternative {
        condition: Some(&CONTROL_COMMANDER),
        cost: ManaCost::generic(0),
        parts: &[],
    }])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell_or_ability())
        .effect(&Effect::OnStack(StackEffect::ChangeTargets {
            of: target(),
            how: TargetChange::ChooseNew,
        }))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
