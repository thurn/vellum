// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghastlord of Fugue {U/B}{U/B}{U/B}{U/B}{U/B}
//! Creature — Spirit Avatar, 4/4
//!
//! This creature can't be blocked.
//! Whenever this creature deals combat damage to a player, that player reveals their hand. You
//! choose a card from it. That player exiles that card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhastlordOfFugue
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            reveal(hand_of(&Players::ThatPlayer)),
            choose(
                you(),
                cards_in(Zone::Hand, &Players::ThatPlayer, Filter::Any),
                Prompt::new(Purpose::Choose).most(1),
            ),
            exile(those()),
        ])),
    ])
    .card();
