//! Copies of a spell with cards spliced onto it, or kicked any number of times, which a copy has
//! too ([CR 707.10]): the targets of the spliced text may be changed as the spell's own may
//! ([CR 707.10c]), and a spell countered before the ability that copies it resolves is copied as it
//! last was on the stack ([CR 608.2h]).
//!
//! [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
//! [CR 707.10c]: https://yawgatog.com/resources/magic-rules/#R70710c
//! [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h

use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, stack};

use crate::names;

const SPIKE: &str = names::LAVA_SPIKE;
const RAY: &str = names::GLACIAL_RAY;
const EVERMIND: &str = names::EVERMIND;
const COUNTER: &str = names::COUNTERSPELL;
const INTELLIGENCE: &str = names::SWARM_INTELLIGENCE;
const REBUTTAL: &str = names::PSYCHIC_REBUTTAL;
const DOCTOR: &str = names::THE_SIXTH_DOCTOR;
const CHALICE: &str = names::EVERFLOWING_CHALICE;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;

const FORKED: &[Scenario] = &[
    Scenario::new("Fork's controller aims both the spell and the text spliced onto it anew")
        .interaction(&[SPIKE, RAY])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .hand(P0, &[names::FORK])
        .battlefield(P1, &[MOUNTAIN; 3])
        .hand(P1, &[SPIKE, RAY])
        .actions(&[
            THEM.casts(SPIKE),
            THEM.picks_up_to(RAY),
            THEM.targets_player(ME),
            THEM.targets_player(ME),
            ME.casts(names::FORK),
            Resolve,
            ME.targets_player(THEM),
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            THEM.life(15),
            ME.life(20),
            Resolve,
            THEM.life(15),
            ME.life(15),
        ]),
    Scenario::new("Fork's controller may change only the target of the spliced text")
        .interaction(&[SPIKE, RAY])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .hand(P0, &[names::FORK])
        .battlefield(P1, &[MOUNTAIN; 3])
        .hand(P1, &[SPIKE, RAY])
        .actions(&[
            THEM.casts(SPIKE),
            THEM.picks_up_to(RAY),
            THEM.targets_player(ME),
            THEM.targets_player(ME),
            ME.casts(names::FORK),
            Resolve,
            ME.targets_player(ME),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(18),
            ME.life(17),
        ]),
];

/// Swarm Intelligence copies a spell that its caster counters in response to the ability.
const COUNTERED: &[Scenario] = &[
    Scenario::new("The copy of a countered spell has the text spliced onto it")
        .interaction(&[SPIKE, EVERMIND, COUNTER])
        .battlefield(
            P0,
            &[INTELLIGENCE, MOUNTAIN, ISLAND, ISLAND, ISLAND, ISLAND],
        )
        .hand(P0, &[SPIKE, EVERMIND])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[COUNTER])
        .actions(&[
            ME.casts(SPIKE),
            ME.picks_up_to(EVERMIND),
            ME.targets_player(THEM),
            stack(2),
            THEM.casts(COUNTER),
            Resolve,
            ME.has(Zone::Graveyard, SPIKE, 1),
            stack(1),
            Resolve,
            ME.yes(),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            // Evermind, which was only revealed, and the card drawn.
            ME.has_cards(Zone::Hand, 2),
        ]),
    Scenario::new("The copy of a countered spell aims the text spliced onto it anew")
        .interaction(&[SPIKE, RAY, COUNTER])
        .battlefield(P0, &[INTELLIGENCE, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[SPIKE, RAY])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[COUNTER])
        .actions(&[
            ME.casts(SPIKE),
            ME.picks_up_to(RAY),
            ME.targets_player(THEM),
            ME.targets_player(THEM),
            THEM.casts(COUNTER),
            Resolve,
            Resolve,
            ME.yes(),
            ME.targets_player(THEM),
            ME.targets_player(ME),
            Resolve,
            THEM.life(17),
            ME.life(18),
        ]),
];

const REBUTTED: &[Scenario] =
    &[
        Scenario::new(
            "Psychic Rebuttal's copy aims the text spliced onto the countered spell anew",
        )
        .interaction(&[SPIKE, RAY])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[ISLAND, ISLAND])
        .hand(P0, &[REBUTTAL])
        .graveyard(P0, &[names::LIGHTNING_BOLT, names::LIGHTNING_BOLT])
        .battlefield(P1, &[MOUNTAIN; 3])
        .hand(P1, &[SPIKE, RAY])
        .actions(&[
            THEM.casts(SPIKE),
            THEM.picks_up_to(RAY),
            THEM.targets_player(ME),
            THEM.targets_player(ME),
            ME.casts(REBUTTAL),
            Resolve,
            ME.yes(),
            ME.targets_player(THEM),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(15),
            ME.life(20),
        ]),
    ];

const KICKED: &[Scenario] =
    &[
        Scenario::new("The copy of a countered artifact spell was kicked as often as the spell")
            .interaction(&[CHALICE, COUNTER])
            .battlefield(P0, &[DOCTOR, ISLAND, ISLAND, ISLAND, ISLAND])
            .hand(P0, &[CHALICE])
            .battlefield(P1, &[ISLAND, ISLAND])
            .hand(P1, &[COUNTER])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: CHALICE,
                    face: FaceIx::FRONT,
                    costs: Castings::NONE,
                },
                ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
                stack(2),
                THEM.casts(COUNTER),
                Resolve,
                ME.has(Zone::Graveyard, CHALICE, 1),
                Resolve,
                ME.controls(CHALICE, 1),
                ME.counters(CHALICE, CounterKind::Charge, 2),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::FORK, FORKED),
    (INTELLIGENCE, COUNTERED),
    (REBUTTAL, REBUTTED),
    (DOCTOR, KICKED),
];
