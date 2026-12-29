// Generated from the card store by `just card header`: notes go below the end marker.
//! Fear of Sleep Paralysis {5}{U}
//! Enchantment Creature — Nightmare, 6/6
//!
//! Flying
//! Eerie — Whenever this creature or another enchantment you control enters and whenever you fully
//! unlock a Room, tap up to one target creature and put a stun counter on it.
//! Stun counters can't be removed from permanents your opponents control. (They won't untap if they
//! have stun counters.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const EVENT_TRIGGER_1: Trigger = Trigger::fully_unlocks_room(Players::You);
const EVENT_TRIGGER_2: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
)
.also(&EVENT_TRIGGER_1);

pub static CARD: CardDef = Printed::FearOfSleepParalysis
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&EVENT_TRIGGER_2)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&sequence(&[
                Effect::Tap(target()),
                add_counters(target(), CounterKind::Stun, 1),
            ])),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::RemoveCounters {
                on: permanents(Filter::Whose(&Players::EachOpponent)),
                kind: CounterKind::Stun,
            },
            when: When::Never,
        }),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::And])
        .refers(&[(1, Reference::It)])])
    .flavor_words(&[FlavorWord::new(0, "Eerie")])
    .card();
