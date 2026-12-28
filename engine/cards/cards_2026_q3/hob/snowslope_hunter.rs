// Generated from the card store by `just card header`: notes go below the end marker.
//! Snowslope Hunter {2}{R}
//! Creature — Goblin Ranger, 2/3
//!
//! Sacrifice another creature or artifact: Exile the top card of your library. You may play it
//! until the end of your next turn. Activate only during your turn and only once each turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SnowslopeHunter
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice_another(
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ARTIFACT),
            ]),
        )]))
        .once_each_turn()
        .during_your_turn()
        .effect(&sequence(&[
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfYourNextTurn,
                CastTerms::PLAIN.played(),
            ),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
