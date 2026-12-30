// Generated from the card store by `just card header`: notes go below the end marker.
//! Temporal Distortion {3}{U}{U}
//! Enchantment
//!
//! Whenever a creature or land becomes tapped, put an hourglass counter on it.
//! Each permanent with an hourglass counter on it doesn't untap during its controller's untap step.
//! At the beginning of each player's upkeep, remove all hourglass counters from permanents that
//! player controls.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TemporalDistortion
    .abilities(&[
        Ability::triggered(&Trigger::becomes_tapped(vellum_card::Subject::A(
            Filter::AnyOf(&[Filter::Types(Types::CREATURE), Filter::Types(Types::LAND)]),
        )))
        .effect(&add_counters(
            Objects::TriggeredOn,
            CounterKind::Hourglass,
            1,
        )),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(permanents(with_counter(CounterKind::Hourglass))),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer)).effect(
            &remove_all_counters_of_kind(
                &permanents_controlled_by(&Players::ThatPlayer, Filter::Any),
                CounterKind::Hourglass,
            ),
        ),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(0, Reference::It)]),
        Wording::of(1).says_each(),
    ])
    .card();
