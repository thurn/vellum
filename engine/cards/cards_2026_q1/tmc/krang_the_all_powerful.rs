// Generated from the card store by `just card header`: notes go below the end marker.
//! Krang, the All-Powerful {4}{U}
//! Legendary Artifact Creature — Utrom Robot, 3/3
//!
//! If a player drawing a card causes a triggered ability of a permanent you control to trigger,
//! that ability triggers an additional time.
//! Whenever a player draws their second card each turn, put a +1/+1 counter on Krang.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KrangTheAllPowerful
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::TriggersAgain {
                sources: TriggerSources::Permanents(Filter::Whose(&Players::You)),
                cause: TriggerCause::CardDrawn,
                spells: false,
                another: false,
            },
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::draws_nth(Players::EachPlayer, 2)).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
