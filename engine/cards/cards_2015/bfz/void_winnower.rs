// Generated from the card store by `just card header`: notes go below the end marker.
//! Void Winnower {9}
//! Creature — Eldrazi, 11/9
//!
//! Your opponents can't cast spells with even mana values. (Zero is even.)
//! Your opponents can't block with creatures with even mana values.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoidWinnower
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachOpponent,
            what: Governed::CastSpells(mana_value_even()),
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(permanents(Filter::All(&[
                creature(),
                Filter::Whose(&Players::EachOpponent),
                mana_value_even(),
            ]))),
            when: When::Never,
        }),
    ])
    .card();
