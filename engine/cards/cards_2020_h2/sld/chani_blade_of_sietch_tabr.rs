// Generated from the card store by `just card header`: notes go below the end marker.
//! Chani, Blade of Sietch Tabr {3}{R}{G}
//! Legendary Creature — Human Warrior, 3/3
//!
//! Double strike
//! You may play an additional land on each of your turns.
//! Landfall — Whenever a land you control enters, put a +1/+1 counter on target creature. If that
//! land is a Desert, that creature gains vigilance, hexproof, and haste until end of turn.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChaniBladeOfSietchTabr
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::ExtraLandPlays(1),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            vellum_card::Subject::A(Filter::All(&[land(), yours()])),
        ))
        .landfall()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            if_then(
                Condition::Is(that_card(), Filter::Subtype(Subtype::Desert)),
                &modify(
                    target(),
                    &[Modification::AddKeywords(
                        Keywords::VIGILANCE
                            .union(Keywords::HEXPROOF)
                            .union(Keywords::HASTE),
                    )],
                    Duration::EndOfTurn,
                ),
            ),
        ])),
    ])
    .card();
