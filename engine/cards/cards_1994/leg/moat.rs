// Generated from the card store by `just card header`: notes go below the end marker.
//! Moat {2}{W}{W}
//! Enchantment
//!
//! Creatures without flying can't attack.
// End of the generated card header.
// Provisional (unread 8a391a719a56, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Moat
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Attack {
            attackers: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
            ])),
            unless_defender_controls: None,
        },
        when: When::Never,
    })])
    .card();
