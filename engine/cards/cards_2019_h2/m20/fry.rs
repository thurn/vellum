// Generated from the card store by `just card header`: notes go below the end marker.
//! Fry {1}{R}
//! Instant
//!
//! This spell can't be countered.
//! Fry deals 5 damage to target creature or planeswalker that's white or blue.
// End of the generated card header.
// Provisional (unread 689665a349bd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Fry
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Colors(Colors::WHITE.union(Colors::BLUE)),
                    ]),
                    Filter::All(&[
                        Filter::Types(Types::PLANESWALKER),
                        Filter::Colors(Colors::WHITE.union(Colors::BLUE)),
                    ]),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(5),
            }),
    ])
    .card();
