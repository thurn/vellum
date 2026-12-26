// Generated from the card store by `just card header`: notes go below the end marker.
//! Tetsuko Umezawa, Fugitive {1}{U}
//! Legendary Creature — Human Rogue, 1/3
//!
//! Creatures you control with power or toughness 1 or less can't be blocked.
// End of the generated card header.
// Provisional (unread dd93725f47af, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TetsukoUmezawaFugitive
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BeBlocked(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::AnyOf(&[power_at_most(1), toughness_at_most(1)]),
        ]))),
        when: When::AsUsual,
    })])
    .card();
