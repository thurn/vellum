// Generated from the card store by `just card header`: notes go below the end marker.
//! Grievous Wound {3}{B}{B}
//! Enchantment — Aura
//!
//! Enchant player
//! Enchanted player can't gain life.
//! Whenever enchanted player is dealt damage, they lose half their life, rounded up.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrievousWound
    .abilities(&[
        Ability::spell().target(&TargetSpec::player()),
        Ability::rule_change(&RuleChange {
            players: Players::Enchanted,
            what: Governed::Player(PlayerRules::CANT_GAIN_LIFE),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::player_dealt_damage(Players::Enchanted, false)).effect(
            &Effect::LoseLife {
                player: Players::ThatPlayer,
                amount: Amount::Half {
                    of: &Amount::Life(Players::ThatPlayer),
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
