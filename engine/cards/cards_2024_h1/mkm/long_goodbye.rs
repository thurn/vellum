// Generated from the card store by `just card header`: notes go below the end marker.
//! Long Goodbye {1}{B}
//! Instant
//!
//! This spell can't be countered. (This includes by the ward ability.)
//! Destroy target creature or planeswalker with mana value 3 or less.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LongGoodbye
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Types(Types::PLANESWALKER),
                    ]),
                    mana_value_at_most(3),
                ]),
            ))
            .effect(&destroy(target())),
    ])
    .card();
