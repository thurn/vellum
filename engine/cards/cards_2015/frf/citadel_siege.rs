// Generated from the card store by `just card header`: notes go below the end marker.
//! Citadel Siege {2}{W}{W}
//! Enchantment
//!
//! As this enchantment enters, choose Khans or Dragons.
//! • Khans — At the beginning of combat on your turn, put two +1/+1 counters on target creature you
//! control.
//! • Dragons — At the beginning of combat on each opponent's turn, tap target creature that player
//! controls.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CitadelSiege
    .anchors(&["Khans", "Dragons"])
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Anchor)),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::permanent(Filter::All(&[creature(), yours()])))
            .effect(&add_counters(target(), CounterKind::PlusOne, 2))
            .anchored(0),
        Ability::triggered(&Trigger::step(
            TurnStep::BeginningOfCombat,
            Players::EachOpponent,
        ))
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Whose(&Players::ThatPlayer),
        ])))
        .effect(&Effect::Tap(target()))
        .anchored(1),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SIEGE: &str = Card::CitadelSiege;
    const CREATURE: &str = Prop::Vanilla;
    const CONFISCATE: &str = Card::Confiscate;
    const PLAINS: &str = Card::Plains;
    const ISLAND: &str = Card::Island;

    const TABLE: Scenario = Scenario::setup()
        .seats(3)
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, CREATURE])
        .battlefield(P1, &[CREATURE])
        .battlefield(P2, &[CREATURE])
        .hand(P0, &[SIEGE])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .library(P2, &[PLAINS; 3]);

    pub const SCENARIOS: &[Scenario] = &[
        TABLE
            .titled("Citadel Siege with Khans puts two counters in your combat only")
            .actions(&[
                ME.casts(SIEGE),
                Resolve,
                ME.chooses_anchor("Khans"),
                advance_to(1, TurnStep::BeginningOfCombat),
                Resolve,
                ME.counters(CREATURE, CounterKind::PlusOne, 2),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.done_attacking(),
                advance_to(2, TurnStep::PostcombatMain),
                ME.counters(CREATURE, CounterKind::PlusOne, 2),
                Player(P1).tapped(CREATURE, 0),
            ]),
        TABLE
            .titled("Citadel Siege with Dragons taps only the creature of the player in combat")
            .actions(&[
                ME.casts(SIEGE),
                Resolve,
                ME.chooses_anchor("Dragons"),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::BeginningOfCombat),
                Resolve,
                THEM.tapped(CREATURE, 1),
                Player(P2).tapped(CREATURE, 0),
                ME.tapped(CREATURE, 0),
                advance_to(3, TurnStep::BeginningOfCombat),
                Resolve,
                Player(P2).tapped(CREATURE, 1),
            ]),
        Scenario::new("A stolen Citadel Siege taps its old controller's creature")
            .interaction(&[CONFISCATE])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, CREATURE])
            .battlefield(P1, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
            .hand(P0, &[SIEGE])
            .hand(P1, &[CONFISCATE])
            .library(P0, &[PLAINS; 3])
            .library(P1, &[PLAINS; 3])
            .actions(&[
                ME.casts(SIEGE),
                Resolve,
                ME.chooses_anchor("Dragons"),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(CONFISCATE),
                THEM.targets(SIEGE),
                Resolve,
                THEM.controls(SIEGE, 1),
                advance_to(3, TurnStep::BeginningOfCombat),
                Resolve,
                ME.tapped(CREATURE, 1),
            ]),
    ];
}
