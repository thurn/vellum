// Generated from the card store by `just card header`: notes go below the end marker.
//! Rapid Augmenter {1}{U}{R}
//! Creature — Otter Artificer, 1/3
//!
//! Haste
//! Whenever another creature you control with base power 1 enters, it gains haste until end of
//! turn.
//! Whenever another creature you control enters, if it wasn't cast, put a +1/+1 counter on this
//! creature and this creature can't be blocked this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BASE_POWER_1_ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        base_power_is(1),
    ])),
);

const ANOTHER_CREATURE_ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::RapidAugmenter
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&BASE_POWER_1_ENTERS).effect(&modify(
            that_card(),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&ANOTHER_CREATURE_ENTERS)
            .only_if(&Condition::Not(&Condition::Cast(Objects::TriggeredOn)))
            .effect(&sequence(&[
                add_counters(this(), CounterKind::PlusOne, 1),
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::BeBlocked(this()),
                        when: When::AsUsual,
                    },
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(0, Reference::It)]),
        Wording::of(1).joined(&[Join::And]).refers(&[
            (0, Reference::It),
            (1, Reference::Name),
            (2, Reference::Name),
        ]),
    ])
    .card();
