// Generated from the card store by `just card header`: notes go below the end marker.
//! Share the Spoils {1}{R}
//! Enchantment
//!
//! When this enchantment enters and whenever an opponent loses the game, exile the top card of each
//! player's library.
//! During each player's turn, that player may play a land or cast a spell from among cards exiled
//! with this enchantment, and they may spend mana as though it were mana of any color to cast that
//! spell. When they do, exile the top card of their library.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const OPPONENT_LOSES: Trigger = Trigger::player_loses(Players::EachOpponent);

pub static CARD: CardDef = Printed::ShareTheSpoils
    .abilities(&[
        Ability::triggered(&const { Trigger::ENTERS.also(&OPPONENT_LOSES) })
            .effect(&exile_linked(top_of_library(&each_player(), 1))),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::LinkedPlayOnOwnTurn,
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::plays_this_way(Players::EachPlayer, Filter::Any))
            .effect(&exile_linked(top_of_library(&that_player(), 1))),
    ])
    .card();
