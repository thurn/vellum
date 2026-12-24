// Generated from the card store by `just card header`: notes go below the end marker.
//! Run Over {1}{G}
//! Instant
//!
//! This spell costs {1} less to cast if it targets a Mount or Vehicle you control.
//! Target creature you control deals damage equal to its power to target creature an opponent
//! controls.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RunOver
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Targets {
                what: &Recipients::Permanents(permanents(Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Subtype(Subtype::Mount),
                        Filter::Subtype(Subtype::Vehicle),
                    ]),
                    yours(),
                ]))),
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
                        Filter::Whose(&Players::EachOpponent),
                    ]),
                ),
            ])
            .effect(&damage_from(
                target(),
                &Recipients::Permanents(nth_target(1)),
                Amount::Power(target()),
            )),
    ])
    .card();
