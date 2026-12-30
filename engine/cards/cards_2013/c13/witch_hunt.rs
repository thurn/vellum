// Generated from the card store by `just card header`: notes go below the end marker.
//! Witch Hunt {4}{R}
//! Enchantment
//!
//! Players can't gain life.
//! At the beginning of your upkeep, this enchantment deals 4 damage to you.
//! At the beginning of your end step, target opponent chosen at random gains control of this
//! enchantment.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WitchHunt
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Player(PlayerRules::CANT_GAIN_LIFE),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&deal_damage_to(you(), 4)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .target(&TargetSpec::opponent().at_random())
            .effect(&modify(
                this(),
                &[Modification::ControlBy(&target_player())],
                Duration::Indefinite,
            )),
    ])
    .card();
