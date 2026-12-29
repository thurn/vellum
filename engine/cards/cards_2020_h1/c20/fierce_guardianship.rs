// Generated from the card store by `just card header`: notes go below the end marker.
//! Fierce Guardianship {2}{U}
//! Instant
//!
//! If you control a commander, you may cast this spell without paying its mana cost.
//! Counter target noncreature spell.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CONTROL_COMMANDER: Condition = exists(&permanents(Filter::All(&[
    Filter::Commander,
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::FierceGuardianship
    .casting(&[CastingOption::Alternative {
        condition: Some(&CONTROL_COMMANDER),
        cost: ManaCost::generic(0),
        parts: &[],
    }])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Not(&Filter::Types(Types::CREATURE)),
        ))
        .effect(&counter(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
