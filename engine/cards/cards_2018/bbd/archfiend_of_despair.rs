// Generated from the card store by `just card header`: notes go below the end marker.
//! Archfiend of Despair {6}{B}{B}
//! Creature — Demon, 6/6
//!
//! Flying
//! Your opponents can't gain life.
//! At the beginning of each end step, each opponent loses life equal to the life that player lost
//! this turn. (Damage causes loss of life.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArchfiendOfDespair
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachOpponent,
            what: Governed::Player(PlayerRules::CANT_GAIN_LIFE),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer)).effect(
            &for_each_player(
                each_opponent(),
                &Effect::LoseLife {
                    player: that_player(),
                    amount: Amount::Tally(Players::ThatPlayer, Tally::LifeLost, Span::ThisTurn),
                },
            ),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
