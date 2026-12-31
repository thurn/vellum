// Generated from the card store by `just card header`: notes go below the end marker.
//! Telekinesis {U}{U}
//! Instant
//!
//! Tap target creature. Prevent all combat damage that would be dealt by that creature this turn.
//! It doesn't untap during its controller's next two untap steps.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Telekinesis
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::Tap(target()),
            prevent_all_combat_damage(target(), PreventSide::By),
            Effect::Keyword(&KeywordEffect::NextTime(NextTime::SkipUntaps {
                objects: target(),
                steps: 2,
            })),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
