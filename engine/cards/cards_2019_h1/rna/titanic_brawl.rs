// Generated from the card store by `just card header`: notes go below the end marker.
//! Titanic Brawl {1}{G}
//! Instant
//!
//! This spell costs {1} less to cast if it targets a creature you control with a +1/+1 counter on
//! it.
//! Target creature you control fights target creature you don't control. (Each deals damage equal
//! to its power to the other.)
// End of the generated card header.
// Provisional (unread 9319b46f6b23, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TitanicBrawl
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Targets {
                what: &Recipients::Permanents(Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        with_counter(CounterKind::PlusOne),
                    ]),
                }),
                only: false,
            },
            SpellCost::Less(1),
        ))
        .on_the_stack(),
        Ability::spell()
            .targeting(&[
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                ),
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::Whose(&Players::You)),
                    ]),
                ),
            ])
            .effect(&fight(target(), nth_target(1))),
    ])
    .card();
