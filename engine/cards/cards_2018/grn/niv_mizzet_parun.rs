// Generated from the card store by `just card header`: notes go below the end marker.
//! Niv-Mizzet, Parun {U}{U}{U}{R}{R}{R}
//! Legendary Creature — Dragon Wizard, 5/5
//!
//! This spell can't be countered.
//! Flying
//! Whenever you draw a card, Niv-Mizzet deals 1 damage to any target.
//! Whenever a player casts an instant or sorcery spell, you draw a card.
// End of the generated card header.
// Provisional (unread bc26c594ab0d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NivMizzetParun
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(&const { Trigger::draws(Players::You) })
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
        Ability::triggered(&Trigger::casts(each_player(), instant_or_sorcery()))
            .says_you()
            .effect(&draw(you(), 1)),
    ])
    .card();
