// Generated from the card store by `just card header`: notes go below the end marker.
//! Havoc Festival {4}{B}{R}
//! Enchantment
//!
//! Players can't gain life.
//! At the beginning of each player's upkeep, that player loses half their life, rounded up.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HavocFestival
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Player(PlayerRules::CANT_GAIN_LIFE),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer)).effect(
            &Effect::LoseLife {
                player: that_player(),
                amount: Amount::Half {
                    of: &Amount::Life(that_player()),
                    round_up: true,
                },
            },
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
