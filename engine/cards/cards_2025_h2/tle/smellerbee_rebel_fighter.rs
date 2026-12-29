// Generated from the card store by `just card header`: notes go below the end marker.
//! Smellerbee, Rebel Fighter {3}{R}
//! Legendary Creature — Human Rebel Ally, 3/3
//!
//! First strike
//! Other creatures you control have haste.
//! Whenever Smellerbee attacks, you may discard your hand. If you do, draw cards equal to the
//! number of attacking creatures.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SmellerbeeRebelFighter
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        whenever_attacks(&sequence(&[
            may(
                you(),
                &Effect::Discard {
                    player: you(),
                    count: Amount::Count(&hand_of(&Players::You)),
                },
            ),
            if_then(
                Condition::Did,
                &Effect::Draw {
                    player: you(),
                    count: Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Attacking,
                    ]))),
                },
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
