// Generated from the card store by `just card header`: notes go below the end marker.
//! Thought Distortion {4}{B}{B}
//! Sorcery
//!
//! This spell can't be countered.
//! Target opponent reveals their hand. Exile all noncreature, nonland cards from that player's hand
//! and graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThoughtDistortion
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::spell()
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                reveal(hand_of(&target_player())),
                exile(Objects::And(
                    &cards_in(
                        Zone::Hand,
                        &target_player(),
                        Filter::Not(&Filter::Types(Types::CREATURE.union(Types::LAND))),
                    ),
                    &cards_in(
                        Zone::Graveyard,
                        &target_player(),
                        Filter::Not(&Filter::Types(Types::CREATURE.union(Types::LAND))),
                    ),
                )),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
