// Generated from the card store by `just card header`: notes go below the end marker.
//! Falter {1}{R}
//! Instant
//!
//! Creatures without flying can't block this turn.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Falter
    .abilities(&[Ability::spell().effect(&change_rule(
        &RuleChange {
            players: Players::You,
            what: Governed::Block(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
            ]))),
            when: When::Never,
        },
        Duration::EndOfTurn,
    ))])
    .card();
