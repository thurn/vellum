// Generated from the card store by `just card header`: notes go below the end marker.
//! Smashing Success {3}{R}
//! Instant
//!
//! Destroy target artifact or land. If an artifact is destroyed this way, create a Treasure token.
//! (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::SmashingSuccess
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[Filter::Types(Types::ARTIFACT), Filter::Types(Types::LAND)]),
        ))
        .effect(&sequence(&[
            destroy(target()),
            if_then(
                Condition::Is(those(), Filter::Types(Types::ARTIFACT)),
                &create_tokens(you(), &TREASURE, 1),
            ),
        ]))])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
