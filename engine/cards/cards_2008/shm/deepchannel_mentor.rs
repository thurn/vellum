// Generated from the card store by `just card header`: notes go below the end marker.
//! Deepchannel Mentor {5}{U}
//! Creature — Merfolk Rogue, 2/2
//!
//! Blue creatures you control can't be blocked.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeepchannelMentor
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BeBlocked(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Colors(Colors::BLUE),
        ]))),
        when: When::AsUsual,
    })])
    .card();
