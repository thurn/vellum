// Generated from the card store by `just card header`: notes go below the end marker.
//! Moat {2}{W}{W}
//! Enchantment
//!
//! Creatures without flying can't attack.
// End of the generated card header.
// Provisional (unread a76ee023859c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Moat
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Attack(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Keywords(Keywords::FLYING)),
        ]))),
        when: When::Never,
    })])
    .card();
