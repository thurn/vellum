// Generated from the card store by `just card header`: notes go below the end marker.
//! Grand Melee {3}{R}
//! Enchantment
//!
//! All creatures attack each combat if able.
//! All creatures block each combat if able.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrandMelee
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(permanents(Filter::Types(Types::CREATURE))),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BlocksAnyIfAble(permanents(Filter::Types(Types::CREATURE))),
            when: When::AsUsual,
        }),
    ])
    .card();
