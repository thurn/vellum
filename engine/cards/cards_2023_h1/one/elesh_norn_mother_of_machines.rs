// Generated from the card store by `just card header`: notes go below the end marker.
//! Elesh Norn, Mother of Machines {4}{W}
//! Legendary Creature — Phyrexian Praetor, 4/7
//!
//! Vigilance
//! If a permanent entering causes a triggered ability of a permanent you control to trigger, that
//! ability triggers an additional time.
//! Permanents entering don't cause abilities of permanents your opponents control to trigger.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TRIGGER_AGAIN: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::TriggersAgain {
        sources: TriggerSources::Permanents(Filter::Whose(&Players::You)),
        cause: TriggerCause::PermanentEntering(&Filter::Any),
        spells: false,
        another: false,
    },
    when: When::AsUsual,
};

static SILENT_FOR_OPPONENTS: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::EnteringCausesNoTriggersOf {
        entering: Filter::Any,
        sources: Filter::Whose(&Players::EachOpponent),
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::EleshNornMotherOfMachines
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::rule_change(&TRIGGER_AGAIN),
        Ability::rule_change(&SILENT_FOR_OPPONENTS),
    ])
    .card();
