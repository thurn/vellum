// Generated from the card store by `just card header`: notes go below the end marker.
//! Arsenal Thresher {2}{W/B}{U}
//! Artifact Creature — Construct, 2/2
//!
//! As this creature enters, you may reveal any number of other artifact cards from your hand. This
//! creature enters with a +1/+1 counter on it for each card revealed this way.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ARTIFACTS: Filter = Filter::Types(Types::ARTIFACT);
static REVEAL_ARTIFACTS: Replacement = Replacement::reveal_as_enters(1, &ARTIFACTS);

pub static CARD: CardDef = Printed::ArsenalThresher
    .abilities(&[Ability::replacing(&REVEAL_ARTIFACTS)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
