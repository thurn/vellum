// Generated from the card store by `just card header`: notes go below the end marker.
//! Vnwxt, Verbose Host {1}{U}
//! Legendary Creature — Homunculus, 0/4
//!
//! Start your engines! (If you have no speed, it starts at 1. It increases once on each of your
//! turns when an opponent loses life. Max speed is 4.)
//! You have no maximum hand size.
//! Max speed — If you would draw a card, draw two cards instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VnwxtVerboseHost
    .abilities(&[
        Ability::start_your_engines(),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::NO_MAXIMUM_HAND_SIZE),
            when: When::AsUsual,
        }),
        Ability::max_speed(
            Ability::replacing(&Replacement::draws(Players::You)).effect(&draw(you(), 2)),
        ),
    ])
    .card();
