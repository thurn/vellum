// Generated from the card store by `just card header`: notes go below the end marker.
//! Ruthless Invasion {3}{R/P}
//! Sorcery
//!
//! ({R/P} can be paid with either {R} or 2 life.)
//! Nonartifact creatures can't block this turn.
// End of the generated card header.
// Provisional (unread 3373bd54aa57, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RuthlessInvasion
    .abilities(&[Ability::spell().effect(&change_rule(
        &RuleChange {
            players: Players::You,
            what: Governed::Block(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Types(Types::ARTIFACT)),
            ]))),
            when: When::Never,
        },
        Duration::EndOfTurn,
    ))])
    .card();
