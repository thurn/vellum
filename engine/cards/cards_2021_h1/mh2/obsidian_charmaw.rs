// Generated from the card store by `just card header`: notes go below the end marker.
//! Obsidian Charmaw {3}{R}{R}
//! Creature — Dragon, 4/4
//!
//! This spell costs {1} less to cast for each land your opponents control that could produce {C}.
//! Flying
//! When this creature enters, destroy target nonbasic land an opponent controls.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ObsidianCharmaw
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange::costs_less_for_each(&Amount::Count(&permanents(
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::EachOpponent),
                Filter::CouldProduceColorless,
            ]),
        ))))
        .on_the_stack(),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::EachOpponent),
                    Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
                ]),
            ))
            .effect(&destroy(target())),
    ])
    .card();
