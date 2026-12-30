// Generated from the card store by `just card header`: notes go below the end marker.
//! Chani, Blade of Sietch Tabr {3}{R}{G}
//! Legendary Creature — Human Warrior, 3/3
//!
//! Double strike
//! You may play an additional land on each of your turns.
//! Landfall — Whenever a land you control enters, put a +1/+1 counter on target creature. If that
//! land is a Desert, that creature gains vigilance, hexproof, and haste until end of turn.
// End of the generated card header.
// Provisional (proof, no-oracle, ui): `just set debt` says what is left to settle.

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

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A Desert that enters also grants hexproof to the creature")
                .interaction(&[Card::Desert])
                .battlefield(P0, &[Card::ChaniBladeOfSietchTabr])
                .hand(P0, &[Card::Desert])
                .actions(&[
                    ME.plays(Card::Desert),
                    Resolve,
                    ME.pt(Card::ChaniBladeOfSietchTabr, 4, 4),
                ]),
        ];
}
