//! Sacrifices that pay part of a cost, and losing life unless a player sacrifices a permanent
//! or discards a card ([CR 118.12a]): "[A player may do something else]. If [that player
//! doesn't], [do something]."
//!
//! [CR 118.12a]: https://yawgatog.com/resources/magic-rules/#R11812a

use vellum_engine::state::CounterKind;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const VIPER: &str = names::ROTTENMOUTH_VIPER;
const MENTOR: &str = names::STARSEER_MENTOR;
const INTIMIDATOR: &str = names::THORNPLATE_INTIMIDATOR;
const BOLT: &str = names::LIGHTNING_BOLT;
const BEARS: &str = props::GREEN_CREATURE.card;
const THOPTER: &str = props::COLORLESS_CREATURE.card;

/// "This spell costs {1} less to cast for each permanent sacrificed this way", and "each
/// opponent loses 4 life unless that player sacrifices a nonland permanent of their choice or
/// discards a card" for each blight counter.
const VIPER_SCENARIOS: &[Scenario] = &[
    Scenario::new("Rottenmouth Viper costs {1} less for each permanent sacrificed")
        .battlefield(
            P0,
            &[
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                BEARS,
                BEARS,
                THOPTER,
            ],
        )
        .hand(P0, &[VIPER])
        .actions(&[
            ME.casts(VIPER),
            ME.picks_up_to(BEARS),
            ME.picks_up_to(THOPTER),
            ME.done_picking(),
            ME.controls(THOPTER, 0),
            ME.controls(BEARS, 1),
            ME.tapped(names::SWAMP, 4),
            Resolve,
            Resolve,
            THEM.life(16),
        ]),
    Scenario::new("Rottenmouth Viper asks once for each blight counter and drains the rest")
        .permanents(
            P0,
            &[Permanent::new(VIPER).counters(CounterKind::Blight, 2)],
        )
        .battlefield(P1, &[BEARS])
        .hand(P1, &[names::FOREST])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(VIPER),
            advance_to(1, TurnStep::DeclareAttackers),
            Resolve,
            THEM.picks_up_to(BEARS),
            THEM.picks_up_to(names::FOREST),
            THEM.has(Zone::Graveyard, BEARS, 1),
            THEM.has(Zone::Graveyard, names::FOREST, 1),
            // 4 life for the third counter, and 6 combat damage.
            THEM.life(10),
        ]),
];

/// "Target opponent loses 3 life unless they sacrifice a nonland permanent of their choice or
/// discard a card", at the end step of a turn in which you gained or lost life.
const MENTOR_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Starseer Mentor's opponent discards a card to keep their life")
            .interaction(&[BOLT])
            .battlefield(P0, &[MENTOR, names::MOUNTAIN])
            .hand(P0, &[BOLT])
            .hand(P1, &[names::FOREST])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(ME),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(1, TurnStep::End),
                stack(1),
                Resolve,
                THEM.picks_up_to(names::FOREST),
                THEM.has(Zone::Graveyard, names::FOREST, 1),
                THEM.life(20),
            ]),
    ];

/// "When this creature enters, target opponent loses 3 life unless they sacrifice a nonland
/// permanent of their choice or discard a card."
const INTIMIDATOR_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Thornplate Intimidator's opponent may decline and lose 3 life")
            .battlefield(P0, &[names::SWAMP; 4])
            .hand(P0, &[INTIMIDATOR])
            .battlefield(P1, &[BEARS])
            .actions(&[
                ME.casts(INTIMIDATOR),
                Resolve,
                Resolve,
                THEM.done_picking(),
                THEM.controls(BEARS, 1),
                THEM.life(17),
            ]),
    ];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (VIPER, VIPER_SCENARIOS),
    (MENTOR, MENTOR_SCENARIOS),
    (INTIMIDATOR, INTIMIDATOR_SCENARIOS),
];
