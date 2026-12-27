// Generated from the card store by `just card header`: notes go below the end marker.
//! Indomitable Creativity {X}{R}{R}{R}
//! Sorcery
//!
//! Destroy X target artifacts and/or creatures. For each permanent destroyed this way, its
//! controller reveals cards from the top of their library until an artifact or creature card is
//! revealed and exiles that card. Those players put the exiled cards onto the battlefield, then
//! shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ARTIFACT_OR_CREATURE: Filter = Filter::Types(Types::ARTIFACT.union(Types::CREATURE));

pub static CARD: CardDef = Printed::IndomitableCreativity
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly_x(
            TargetKind::Permanent,
            ARTIFACT_OR_CREATURE,
        ))
        .effect(&sequence(&[
            destroy(target()),
            reveal_for_destroyed(ARTIFACT_OR_CREATURE),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
