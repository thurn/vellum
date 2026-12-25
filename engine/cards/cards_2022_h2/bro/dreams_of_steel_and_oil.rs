// Generated from the card store by `just card header`: notes go below the end marker.
//! Dreams of Steel and Oil {B}
//! Sorcery
//!
//! Target opponent reveals their hand. You choose an artifact or creature card from it, then choose
//! an artifact or creature card from their graveyard. Exile the chosen cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ARTIFACT_OR_CREATURE: Filter = Filter::Types(Types::ARTIFACT.union(Types::CREATURE));

pub static CARD: CardDef = Printed::DreamsOfSteelAndOil
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            choose(
                you(),
                cards_in(Zone::Hand, &target_player(), ARTIFACT_OR_CREATURE),
                Prompt::new(Purpose::Choose).most(1),
            ),
            exile(those()),
            choose(
                you(),
                cards_in(Zone::Graveyard, &target_player(), ARTIFACT_OR_CREATURE),
                Prompt::new(Purpose::Choose).most(1),
            ),
            exile(those()),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
