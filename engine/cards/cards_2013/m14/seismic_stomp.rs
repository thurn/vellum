// Generated from the card store by `just card header`: notes go below the end marker.
//! Seismic Stomp {1}{R}
//! Sorcery
//!
//! Creatures without flying can't block this turn.
// End of the generated card header.
// Provisional (unread 6f01e6793725, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeismicStomp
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
