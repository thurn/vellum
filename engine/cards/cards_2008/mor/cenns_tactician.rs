// Generated from the card store by `just card header`: notes go below the end marker.
//! Cenn's Tactician {W}
//! Creature — Kithkin Soldier, 1/1
//!
//! {W}, {T}: Put a +1/+1 counter on target Soldier creature.
//! Each creature you control with a +1/+1 counter on it can block an additional creature each
//! combat.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CennsTactician
    .abilities(&[
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Soldier),
                ]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BlockAdditional(
                permanents(Filter::All(&[
                    creature(),
                    yours(),
                    with_counter(CounterKind::PlusOne),
                ])),
                1,
            ),
            when: When::AsUsual,
        }),
    ])
    .card();
