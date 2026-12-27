// Generated from the card store by `just card header`: notes go below the end marker.
//! Awe for the Guilds {2}{R}
//! Sorcery
//!
//! Monocolored creatures can't block this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AweForTheGuilds
    .abilities(&[Ability::spell().effect(&change_rule(
        &RuleChange {
            players: Players::You,
            what: Governed::Block(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colored,
                Filter::Not(&Filter::Multicolored),
            ]))),
            when: When::Never,
        },
        Duration::EndOfTurn,
    ))])
    .card();
