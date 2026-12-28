// Generated from the card store by `just card header`: notes go below the end marker.
//! Reverence {2}{W}{W}
//! Enchantment
//!
//! Creatures with power 2 or less can't attack you.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Reverence
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::AttackYou(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            power_at_most(2),
        ]))),
        when: When::Never,
    })])
    .card();
