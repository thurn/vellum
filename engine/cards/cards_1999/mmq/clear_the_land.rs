// Generated from the card store by `just card header`: notes go below the end marker.
//! Clear the Land {2}{G}
//! Sorcery
//!
//! Each player reveals the top five cards of their library, puts all land cards revealed this way
//! onto the battlefield tapped, and exiles the rest.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClearTheLand
    .abilities(&[Ability::spell().effect(&sequence(&[
        reveal(top_of_library(&Players::EachPlayer, 5)),
        put_onto_battlefield(&PutOnto {
            tapped: true,
            ..onto_battlefield(Objects::Matching(
                &Objects::LookedAt,
                Filter::Types(Types::LAND),
            ))
        }),
        exile(Objects::LookedAt),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
