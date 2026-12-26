// Generated from the card store by `just card header`: notes go below the end marker.
//! Commence the Endgame {4}{U}{U}
//! Instant
//!
//! This spell can't be countered.
//! Draw two cards, then amass Zombies X, where X is the number of cards in your hand. (Put X +1/+1
//! counters on an Army you control. It's also a Zombie. If you don't control an Army, create a 0/0
//! black Zombie Army creature token first.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CommenceTheEndgame
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::spell().where_x().effect(&sequence(&[
            draw(you(), 2),
            Effect::Amass {
                player: you(),
                army: crate::tokens::ZOMBIES,
                count: Amount::Count(&hand_of(&Players::You)),
            },
        ])),
    ])
    .card()
    .creating(&[&crate::tokens::ZOMBIE_ARMY]);
