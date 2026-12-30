// Generated from the card store by `just card header`: notes go below the end marker.
//! Leech Collector {1}{B}
//! Creature — Human Warlock, 2/2
//!
//! Whenever you gain life for the first time each turn, this creature becomes prepared. (While it's
//! prepared, you may cast a copy of its spell. Doing so unprepares it.)
//!
//! Bloodletting {B}
//! Sorcery
//!
//! Each opponent loses 2 life.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::LeechCollectorBloodletting,
    PrintedShape::LeechCollector,
    &[
        Printed::LeechCollector.abilities(&[Ability::triggered(
            &const { Trigger::gains_life(Players::You) },
        )
        .first_time_each_turn()
        .effect(&Effect::SetPrepared {
            objects: this(),
            prepared: true,
        })]),
        Printed::Bloodletting.abilities(&[Ability::spell().effect(&lose_life(each_opponent(), 2))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD_NAME: &str = Card::LeechCollectorBloodletting;
    const COLLECTOR: &str = "Leech Collector";
    const BLOODLETTING: &str = "Bloodletting";
    const MERCY: &str = Card::AngelsMercy;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Gaining life prepares Bloodletting, which drains the opponent")
            .interaction(&[MERCY])
            .battlefield(
                P0,
                &[
                    CARD_NAME,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Swamp,
                ],
            )
            .hand(P0, &[MERCY])
            .actions(&[
                ME.casts(MERCY),
                Resolve,
                ME.life(27),
                Resolve,
                ME.has(Zone::Exile, BLOODLETTING, 1),
                ME.casts_face(BLOODLETTING, FaceIx::BACK),
                Resolve,
                THEM.life(18),
                ME.has(Zone::Exile, BLOODLETTING, 0),
            ]),
        Scenario::new("The second life gain of a turn does not prepare Leech Collector again")
            .interaction(&[MERCY])
            .battlefield(
                P0,
                &[
                    CARD_NAME,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Swamp,
                ],
            )
            .hand(P0, &[MERCY, MERCY])
            .actions(&[
                ME.casts(MERCY),
                Resolve,
                Resolve,
                ME.casts_face(BLOODLETTING, FaceIx::BACK),
                Resolve,
                ME.casts(MERCY),
                Resolve,
                stack(0),
                ME.has(Zone::Exile, BLOODLETTING, 0),
            ]),
        Scenario::new("Life gained before Leech Collector entered was the turn's first")
            .interaction(&[MERCY])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .hand(P0, &[MERCY, MERCY, CARD_NAME])
            .actions(&[
                ME.casts(MERCY),
                Resolve,
                ME.casts(COLLECTOR),
                Resolve,
                ME.casts(MERCY),
                Resolve,
                stack(0),
                ME.has(Zone::Exile, BLOODLETTING, 0),
            ]),
        Scenario::new("The opponent gaining life does not prepare Leech Collector")
            .interaction(&[MERCY])
            .battlefield(
                P0,
                &[Card::Plains, Card::Plains, Card::Plains, Card::Plains],
            )
            .battlefield(P1, &[CARD_NAME])
            .hand(P0, &[MERCY])
            .actions(&[
                ME.casts(MERCY),
                Resolve,
                ME.life(27),
                stack(0),
                THEM.has(Zone::Exile, BLOODLETTING, 0),
            ]),
    ];
}
