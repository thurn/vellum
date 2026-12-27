// Generated from the card store by `just card header`: notes go below the end marker.
//! Honored Hierarch {G}
//! Creature — Human Druid, 1/1
//!
//! Renown 1 (When this creature deals combat damage to a player, if it isn't renowned, put a +1/+1
//! counter on it and it becomes renowned.)
//! As long as this creature is renowned, it has vigilance and "{T}: Add one mana of any color."
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HonoredHierarch
    .abilities(&[
        Ability::renown(1),
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: Some(Condition::Renowned(this())),
            modifications: &[
                Modification::AddKeywords(Keywords::VIGILANCE),
                Modification::grant(0),
            ],
        }),
    ])
    .grants(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HIERARCH: &str = Card::HonoredHierarch;
    const BOLT: &str = Card::LightningBolt;
    const GROWTH: &str = Card::GiantGrowth;
    const AFFLICTION: &str = Card::GrimAffliction;
    const FROG: &str = Card::TurnToFrog;
    const CONTROL: &str = Card::MindControl;

    const SETUP: Scenario = Scenario::setup().battlefield(P0, &[HIERARCH]);

    pub const SCENARIOS: &[Scenario] = &[
        SETUP
            .titled("Honored Hierarch gains vigilance and a mana ability once renowned")
            .interaction(&[BOLT])
            .hand(P0, &[BOLT])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(HIERARCH),
                ME.tapped(HIERARCH, 1),
                advance_to(1, TurnStep::PostcombatMain),
                ME.counters(HIERARCH, CounterKind::PlusOne, 1),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(HIERARCH),
                ME.tapped(HIERARCH, 0),
                ME.casts(BOLT),
                ME.targets_player(THEM),
                THEM.life(14),
                ME.tapped(HIERARCH, 1),
            ]),
        SETUP
            .titled("Honored Hierarch stays renowned without its counter")
            .interaction(&[AFFLICTION, BOLT])
            .hand(P0, &[BOLT])
            .hand(P1, &[AFFLICTION])
            .battlefield(P1, &[Card::Swamp, Card::Swamp, Card::Swamp])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.attacks_with(HIERARCH),
                advance_to(1, TurnStep::PostcombatMain),
                ME.passes(),
                THEM.casts(AFFLICTION),
                Resolve,
                THEM.done_picking(),
                ME.counters(HIERARCH, CounterKind::PlusOne, 0),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(HIERARCH),
                ME.tapped(HIERARCH, 0),
                ME.casts(BOLT),
                ME.targets_player(THEM),
                THEM.life(15),
            ]),
        SETUP
            .titled("A renowned Honored Hierarch that loses its abilities has no vigilance")
            .interaction(&[FROG, BOLT])
            .hand(P0, &[BOLT])
            .hand(P1, &[FROG])
            .battlefield(P1, &[Card::Island, Card::Island])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.attacks_with(HIERARCH),
                advance_to(3, TurnStep::Upkeep),
                ME.passes(),
                THEM.casts(FROG),
                // Only passing and a land: nothing to pay {R} with.
                ME.deciding(DecisionKind::Priority, 2),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(HIERARCH),
                ME.tapped(HIERARCH, 1),
            ]),
        SETUP
            .titled("A newly taken renowned Honored Hierarch cannot tap for mana")
            .interaction(&[CONTROL, GROWTH])
            .hand(P1, &[CONTROL, GROWTH])
            .battlefield(
                P1,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(HIERARCH),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(CONTROL),
                Resolve,
                THEM.controls(HIERARCH, 1),
                // Only passing and a land: nothing to pay {G} with.
                THEM.deciding(DecisionKind::Priority, 2),
            ]),
    ];
}
