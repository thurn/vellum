// Generated from the card store by `just card header`: notes go below the end marker.
//! Zoyowa's Justice {1}{R}
//! Instant
//!
//! The owner of target artifact or creature with mana value 1 or greater shuffles it into their
//! library. Then that player discovers X, where X is its mana value. (They exile cards from the top
//! of their library until they exile a nonland card with that mana value or less. They cast it
//! without paying its mana cost or put it into their hand. They put the rest on the bottom in a
//! random order.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ARTIFACT_OR_CREATURE: Filter = Filter::Types(Types::ARTIFACT.union(Types::CREATURE));

pub static CARD: CardDef = Printed::ZoyowasJustice
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            ARTIFACT_OR_CREATURE,
            mana_value_at_least(1),
        ])))
        .effect(&sequence(&[
            shuffle_into(owner_of(target()), target()),
            discover_by(owner_of(target()), Amount::ManaValue(target())),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
