// Generated from the card store by `just card header`: notes go below the end marker.
//! March of Progress {2}{U}
//! Sorcery
//!
//! Choose target artifact creature you control. For each creature chosen this way, create a token
//! that's a copy of it.
//! Overload {6}{U} (You may cast this spell for its overload cost. If you do, change its text by
//! replacing all instances of "target" with "each.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ARTIFACT_CREATURE_YOU_CONTROL: Filter = Filter::All(&[
    Filter::Types(Types::ARTIFACT),
    Filter::Types(Types::CREATURE),
    yours(),
]);

pub static CARD: CardDef = Printed::MarchOfProgress
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::permanent(ARTIFACT_CREATURE_YOU_CONTROL))
            .effect(&create_copy(you(), target())),
        Ability::spell().effect(&create_copy(
            you(),
            permanents(ARTIFACT_CREATURE_YOU_CONTROL),
        )),
    ])
    .casting(&[CastingOption::overload(mana("{6}{U}"), 1)])
    .card();
