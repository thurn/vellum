// Generated from the card store by `just card header`: notes go below the end marker.
//! Ultima {3}{W}{W}
//! Sorcery
//!
//! Destroy all artifacts and creatures. End the turn. (Exile all spells and abilities from the
//! stack, including this card. The player whose turn it is discards down to their maximum hand
//! size. Damage wears off, and "this turn" and "until end of turn" effects end.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Ultima
    .abilities(&[Ability::spell().effect(&sequence(&[
        destroy(permanents(Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::CREATURE),
        ]))),
        end_turn(),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
