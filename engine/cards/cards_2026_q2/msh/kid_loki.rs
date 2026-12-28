// Generated from the card store by `just card header`: notes go below the end marker.
//! Kid Loki {U}
//! Legendary Creature — God Hero Villain, 1/1
//!
//! Each creature you control that you've put one or more +1/+1 counters on this turn has hexproof.
//! Whenever you draw your second card each turn, put a +1/+1 counter on Kid Loki.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::KidLoki
        .abilities(&[
            Ability::static_ability(&LayerSpec {
                affected: permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    yours(),
                    Filter::PutPlusOneCounterOnThisTurn,
                ])),
                condition: None,
                modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
            }),
            Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
                .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        ])
        .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LOKI: &str = Card::KidLoki;
    /// "{3}{W}: Put a +1/+1 counter on target creature."
    const SENTINELS: &str = Card::HighSentinelsOfArashin;
    const PLAINS: &str = Card::Plains;
    const ISLAND: &str = Card::Island;

    pub const SCENARIOS: &[Scenario] = &[
        // The removal spell may target Kid Loki, the Sentinels and the lands, but not the creature
        // that was given the counter this turn. A turn later it may target that one too.
        Scenario::new("Only a creature you put a +1/+1 counter on this turn has hexproof")
            .interaction(&[SENTINELS])
            .battlefield(
                P0,
                &[
                    LOKI,
                    SENTINELS,
                    PLAINS,
                    PLAINS,
                    PLAINS,
                    PLAINS,
                    Prop::GreenCreature,
                ],
            )
            .permanents(
                P0,
                &[Permanent::new(Prop::Vanilla).counters(CounterKind::PlusOne, 1)],
            )
            .hand(P1, &[Prop::Removal, Prop::Removal])
            .battlefield(P1, &[ISLAND, ISLAND, ISLAND])
            .actions(&[
                ME.activates(SENTINELS, 1),
                ME.targets(Prop::GreenCreature),
                Resolve,
                ME.passes(),
                THEM.casts(Prop::Removal),
                THEM.deciding(DecisionKind::Target, 3),
                THEM.targets(Prop::Vanilla),
                ME.has(Zone::Hand, Prop::Vanilla, 1),
                ME.done_attacking(),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(Prop::Removal),
                THEM.deciding(DecisionKind::Target, 3),
                THEM.targets(Prop::GreenCreature),
                ME.has(Zone::Hand, Prop::GreenCreature, 1),
            ]),
    ];
}
