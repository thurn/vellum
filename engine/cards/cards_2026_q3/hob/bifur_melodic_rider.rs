// Generated from the card store by `just card header`: notes go below the end marker.
//! Bifur, Melodic Rider {4}{R/W}{R/W}
//! Legendary Creature — Dwarf Bard, 4/5
//!
//! Storied (If you control three or more artifacts, legendaries, and/or Sagas, you have an enduring
//! story for the rest of the game.)
//! Whenever Bifur enters or attacks, put a +1/+1 counter on target creature.
//! As long as you have an enduring story, if a triggered ability of a Dwarf you control triggers,
//! that ability triggers an additional time.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static COUNTER: Effect = add_counters(target(), CounterKind::PlusOne, 1);

static DWARVES_TRIGGER_AGAIN: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::TriggersAgain {
        sources: TriggerSources::Permanents(Filter::All(&[
            Filter::Subtype(Subtype::Dwarf),
            yours(),
        ])),
        cause: TriggerCause::Any,
        spells: false,
        another: false,
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::BifurMelodicRider
    .keywords(Keywords::STORIED)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&COUNTER),
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::creature())
            .effect(&COUNTER)
            .in_paragraph_before(),
        Ability::rule_change(&DWARVES_TRIGGER_AGAIN).only_if(&Condition::Holds(
            you(),
            vellum_card::PlayerDesignation::EnduringStory,
        )),
    ])
    .card();
