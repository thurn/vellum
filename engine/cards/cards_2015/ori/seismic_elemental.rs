// Generated from the card store by `just card header`: notes go below the end marker.
//! Seismic Elemental {3}{R}{R}
//! Creature — Elemental, 4/4
//!
//! When this creature enters, creatures without flying can't block this turn.
// End of the generated card header.
// Provisional (unread 231e55f2f755, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeismicElemental
    .abilities(&[when_enters(&change_rule(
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
