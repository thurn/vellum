// Generated from the card store by `just card header`: notes go below the end marker.
//! Wash Away {U}
//! Instant
//!
//! Cleave {1}{U}{U} (You may cast this spell for its cleave cost. If you do, remove the words in
//! square brackets.)
//! Counter target spell [that wasn't cast from its owner's hand].
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WashAway
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Spell,
                Filter::Not(&Filter::CastFromOwnersHand),
            ))
            .effect(&counter(target())),
        Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&counter(target())),
    ])
    .casting(&[CastingOption::cleave(mana("{1}{U}{U}"), 1)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
