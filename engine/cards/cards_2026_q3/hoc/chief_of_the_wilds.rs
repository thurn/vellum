// Generated from the card store by `just card header`: notes go below the end marker.
//! Chief of the Wilds {2}{B}{G}
//! Legendary Creature — Wolf, 4/4
//!
//! Menace
//! Whenever another Wolf you control enters, put two +1/+1 counters on Chief of the Wilds.
//! If a triggered ability of another Wolf or battle you control triggers, that ability triggers an
//! additional time.
// End of the generated card header.
// Provisional (unread fa1eb5b350a4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Wolf),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ChiefOfTheWilds
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&add_counters(this(), CounterKind::PlusOne, 2)),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::TriggersAgain {
                sources: TriggerSources::Permanents(Filter::AnyOf(&[
                    Filter::All(&[Filter::Whose(&Players::You), Filter::Subtype(Subtype::Wolf)]),
                    Filter::All(&[Filter::Types(Types::BATTLE), Filter::Whose(&Players::You)]),
                ])),
                cause: TriggerCause::Any,
                spells: false,
                another: true,
            },
            when: When::AsUsual,
        }),
    ])
    .card();
