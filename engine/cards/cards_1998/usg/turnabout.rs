// Generated from the card store by `just card header`: notes go below the end marker.
//! Turnabout {2}{U}{U}
//! Instant
//!
//! Choose artifact, creature, or land. Tap all untapped permanents of the chosen type target player
//! controls, or untap all tapped permanents of that type that player controls.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The types Turnabout lets its controller choose from.
static TYPES: Filter = Filter::Types(Types::ARTIFACT.union(Types::CREATURE).union(Types::LAND));
const OF_THAT_TYPE: Objects =
    permanents_controlled_by(&target_player(), Filter::Chosen(ChosenKind::CardType));

pub static CARD: CardDef = Printed::Turnabout
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            Effect::ChooseValue {
                player: Players::You,
                kind: ChosenKind::CardType,
                among: Some(&TYPES),
            },
            one_of(&[Effect::Tap(OF_THAT_TYPE), Effect::Untap(OF_THAT_TYPE)]),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
