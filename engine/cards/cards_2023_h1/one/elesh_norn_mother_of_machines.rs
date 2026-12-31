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

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Elesh Norn stops an opponent's Arashin Cleric from gaining life")
                .interaction(&[Card::ArashinCleric])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &[Card::Plains, Card::Plains])
                .hand(P0, &[Card::ArashinCleric])
                .library(P0, &[Card::Island; 20])
                .battlefield(P1, &[Card::EleshNornMotherOfMachines])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::cast(P0, Card::ArashinCleric),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 20,
                    }),
                ]),
        ];
}
