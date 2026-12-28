// Generated from the card store by `just card header`: notes go below the end marker.
//! Reed Richards, Smartest Man {5}{U}
//! Legendary Creature — Human Scientist Hero, 2/4
//!
//! Reach
//! You have no maximum hand size.
//! The first time you would draw a card each turn except the first card you draw during each of
//! your draw steps, you draw four cards instead.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReedRichardsSmartestMan
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::NO_MAXIMUM_HAND_SIZE),
            when: When::AsUsual,
        }),
        Ability::replacing(&Replacement::first_draw_except_draw_step_first(
            Players::You,
        ))
        .effect(&draw(you(), 4)),
    ])
    .card();
