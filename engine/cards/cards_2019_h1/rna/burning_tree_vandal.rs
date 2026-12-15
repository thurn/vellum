// Generated from the card store by `just card header`: notes go below the end marker.
//! Burning-Tree Vandal {2}{R}
//! Creature — Human Rogue, 2/1
//!
//! Riot (This creature enters with your choice of a +1/+1 counter or haste.)
//! Whenever this creature attacks, you may discard a card. If you do, draw a card.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurningTreeVandal
    .abilities(&[
        Ability::riot(),
        whenever_attacks(&sequence(&[
            may(you(), &discard(you(), 1)),
            if_then(Condition::Did, &draw(you(), 1)),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use vellum_scenario_types::PermanentState;

    const VANDAL: &str = Card::BurningTreeVandal;
    const MOUNTAINS: &[&str] = &[Card::Mountain; 3];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Burning-Tree Vandal takes haste, attacks and loots")
            .hand(P0, &[VANDAL, Card::Mountain])
            .battlefield(P0, MOUNTAINS)
            .library(P0, &[Card::Island])
            .actions(&[
                ME.casts(VANDAL),
                Resolve,
                ME.no(),
                ME.pt(VANDAL, 2, 1),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(VANDAL),
                Resolve,
                ME.yes(),
                ME.has(Zone::Graveyard, Card::Mountain, 1),
                ME.has(Zone::Hand, Card::Island, 1),
            ]),
        Scenario::new("Burning-Tree Vandal takes the counter and enters without haste")
            .hand(P0, &[VANDAL])
            .battlefield(P0, MOUNTAINS)
            .actions(&[
                ME.casts(VANDAL),
                Resolve,
                ME.yes(),
                ME.counters(VANDAL, CounterKind::PlusOne, 1),
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P0,
                        name: Some(VANDAL),
                        index: 0,
                    },
                    state: PermanentState {
                        colors: Colors::RED,
                        types: Types::CREATURE,
                        subtypes: Subtypes::of(&[Subtype::Human, Subtype::Rogue]),
                        all_creature_types: false,
                        keywords: Keywords::NONE,
                        damage: 0,
                        attached_to: None,
                        enchanted_player: None,
                        pt: Some((3, 2)),
                    },
                }),
            ]),
        Scenario::new("Burning-Tree Vandal doesn't draw when its controller declines to discard")
            .hand(P0, &[VANDAL, Card::Mountain])
            .battlefield(P0, MOUNTAINS)
            .library(P0, &[Card::Island])
            .actions(&[
                ME.casts(VANDAL),
                Resolve,
                ME.no(),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(VANDAL),
                Resolve,
                ME.no(),
                ME.has(Zone::Hand, Card::Mountain, 1),
                ME.has(Zone::Hand, Card::Island, 0),
            ]),
        Scenario::new("Burning-Tree Vandal keeps haste when the opponent gains control of it")
            .interaction(&[Card::ControlMagic])
            .hand(P0, &[VANDAL])
            .battlefield(P0, MOUNTAINS)
            .hand(P1, &[Card::ControlMagic])
            .battlefield(P1, &[Card::Island; 4])
            .actions(&[
                ME.casts(VANDAL),
                Resolve,
                ME.no(),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(Card::ControlMagic),
                Resolve,
                THEM.controls(VANDAL, 1),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(VANDAL),
                Resolve,
                THEM.no(),
                advance_to(2, TurnStep::EndOfCombat),
                ME.life(18),
            ]),
    ];
}
