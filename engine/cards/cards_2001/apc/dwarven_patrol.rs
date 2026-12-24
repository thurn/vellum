// Generated from the card store by `just card header`: notes go below the end marker.
//! Dwarven Patrol {2}{R}
//! Creature — Dwarf, 4/2
//!
//! This creature doesn't untap during your untap step.
//! Whenever you cast a nonred spell, untap this creature.
// End of the generated card header.
// Provisional (unread e9d367d02d2f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DwarvenPatrol
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(
            &const {
                Trigger::casts(
                    Players::You,
                    const { Filter::Not(&Filter::Colors(Colors::RED)) },
                )
            },
        )
        .effect(&Effect::Untap(this())),
    ])
    .card();
