// Generated from the card store by `just card header`: notes go below the end marker.
//! Vandalblast {R}
//! Sorcery
//!
//! Destroy target artifact you don't control.
//! Overload {4}{R} (You may cast this spell for its overload cost. If you do, change "target" in
//! its text to "each.")
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Artifact you don't control".
const NOT_YOURS: Filter = Filter::All(&[
    Filter::Types(Types::ARTIFACT),
    Filter::Not(&Filter::Whose(&Players::You)),
]);

pub static CARD: CardDef = Printed::Vandalblast
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::permanent(NOT_YOURS))
            .effect(&destroy(target())),
        Ability::spell().effect(&destroy(permanents(NOT_YOURS))),
    ])
    .casting(&[CastingOption::overload(mana("{4}{R}"), 1)])
    .card();
