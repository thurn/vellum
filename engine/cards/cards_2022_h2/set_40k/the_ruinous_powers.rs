// Generated from the card store by `just card header`: notes go below the end marker.
//! The Ruinous Powers {2}{B}{R}
//! Enchantment
//!
//! At the beginning of your upkeep, choose an opponent at random. Exile the top card of that
//! player's library. Until end of turn, you may play that card and you may spend mana as though it
//! were mana of any color to cast it. When you cast a spell this way, its owner loses life equal to
//! its mana value.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheRuinousPowers
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            Effect::Choice(ChoiceEffect::OpponentAtRandom {
                not_attacked_last_combat: false,
            }),
            exile(top_of_library(&Players::Chosen, 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().any_color(),
            ),
            delay_with(1, those()),
        ])),
        Ability::triggered(&Trigger::CASTS_THIS_WAY).effect(&Effect::LoseLife {
            player: Players::OwnerOf(Objects::TriggeredOn),
            amount: Amount::ManaValue(Objects::TriggeredOn),
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
