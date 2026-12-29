// Generated from the card store by `just card header`: notes go below the end marker.
//! Mornsong Aria {1}{B}{B}
//! Legendary Enchantment
//!
//! Players can't draw cards or gain life.
//! At the beginning of each player's draw step, that player loses 3 life, searches their library
//! for a card, puts it into their hand, then shuffles.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MornsongAria
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Player(PlayerRules::CANT_DRAW_CARDS),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Player(PlayerRules::CANT_GAIN_LIFE),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::step(TurnStep::Draw, Players::EachPlayer)).effect(&sequence(
            &[
                lose_life(that_player(), 3),
                search(that_player(), Filter::Any, Found::ToHand),
            ],
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
