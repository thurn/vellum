// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragonlord Kolaghan {4}{B}{R}
//! Legendary Creature — Elder Dragon, 6/5
//!
//! Flying, haste
//! Other creatures you control have haste.
//! Whenever an opponent casts a creature or planeswalker spell with the same name as a card in
//! their graveyard, that player loses 10 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "An opponent casts a creature or planeswalker spell with the same name as a card in their
/// graveyard": the graveyard of the player who casts it.
static CASTS_A_NAMESAKE_OF_THEIR_GRAVEYARD: Trigger = Trigger::casts(
    Players::EachOpponent,
    Filter::All(&[
        Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
        Filter::SameNameAs(&graveyard_of(&Players::ThatPlayer)),
    ]),
);

pub static CARD: CardDef = Printed::DragonlordKolaghan
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        Ability::triggered(&CASTS_A_NAMESAKE_OF_THEIR_GRAVEYARD)
            .effect(&lose_life(that_player(), 10)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
