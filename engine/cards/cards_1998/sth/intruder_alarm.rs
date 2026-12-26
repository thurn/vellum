// Generated from the card store by `just card header`: notes go below the end marker.
//! Intruder Alarm {2}{U}
//! Enchantment
//!
//! Creatures don't untap during their controllers' untap steps.
//! Whenever a creature enters, untap all creatures.
// End of the generated card header.
// Provisional (unread 8bdf8d07937e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IntruderAlarm
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(permanents(Filter::Types(Types::CREATURE))),
            when: When::Never,
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Enters,
                    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
                )
            },
        )
        .effect(&Effect::Untap(permanents(Filter::Types(Types::CREATURE)))),
    ])
    .card();
