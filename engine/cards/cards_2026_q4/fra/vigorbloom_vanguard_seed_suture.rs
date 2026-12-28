// Generated from the card store by `just card header`: notes go below the end marker.
//! Vigorbloom Vanguard {1}{G/W}
//! Creature — Troll Druid, 2/2
//!
//! This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so
//! unprepares it.)
//! Each creature you control with a +1/+1 counter on it has vigilance.
//!
//! Seed Suture {G/W}
//! Sorcery
//!
//! Put a +1/+1 counter on target creature. You gain 1 life.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::VigorbloomVanguardSeedSuture,
    PrintedShape::VigorbloomVanguard,
    &[
        Printed::VigorbloomVanguard.abilities(&[
            Ability::replacing(&Replacement::ENTERS_PREPARED),
            Ability::static_ability(&LayerSpec {
                affected: permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    with_counter(CounterKind::PlusOne),
                ])),
                condition: None,
                modifications: &[Modification::AddKeywords(Keywords::VIGILANCE)],
            }),
        ]),
        Printed::SeedSuture.abilities(&[Ability::spell().target(&TargetSpec::creature()).effect(
            &sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                gain_life(you(), 1),
            ]),
        )]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD_NAME: &str = Card::VigorbloomVanguardSeedSuture;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A Vigorbloom Vanguard with a counter attacks without tapping")
                .hand(P0, &[CARD_NAME])
                .battlefield(P0, &[Card::Forest; 3])
                .actions(&[
                    ME.casts("Vigorbloom Vanguard"),
                    Resolve,
                    ME.casts_face("Seed Suture", FaceIx::BACK),
                    Resolve,
                    ME.pt("Vigorbloom Vanguard", 3, 3),
                    ME.life(21),
                    advance_to(3, TurnStep::PrecombatMain),
                    ME.passes(),
                    ME.attacks_with("Vigorbloom Vanguard"),
                    ME.tapped("Vigorbloom Vanguard", 0),
                ]),
        ];
}
