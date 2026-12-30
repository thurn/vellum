//! Two instances of cascade that a permanent gives the colorless spells with mana value 7 or
//! greater its controller casts from their hand, as Zhulodok, Void Gorger does.

use vellum_card::{Castings, FaceIx};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::names;

pub(super) const ZHULODOK: &str = names::ZHULODOK_VOID_GORGER;
/// {7}, which costs nothing with seven artifacts, and whose mana value stays 7.
const ENFORCER: &str = names::MYR_ENFORCER;
const CITADEL: &str = names::DARKSTEEL_CITADEL;
/// {X}{X}, a colorless spell whose mana value on the stack counts X twice.
const BALLISTA: &str = names::WALKING_BALLISTA;
const WASTES: &str = names::WASTES;
const FOREST: &str = names::FOREST;
/// A 4/4 with a mutate cost of {1}{G}{G}.
const GEMRAZER: &str = names::GEMRAZER;
/// {2}, two artifacts with mana value 2.
const STONE: &str = names::MIND_STONE;
const MILLSTONE: &str = names::MILLSTONE;

pub(super) const SCENARIOS: &[Scenario] = &[
    // See [CR 702.85c](https://yawgatog.com/resources/magic-rules/#R70285c): "If a spell has
    // multiple instances of cascade, each triggers separately."
    Scenario::new("A colorless spell with mana value 7 cast from hand for nothing cascades twice")
        .interaction(&[ENFORCER, CITADEL, STONE, MILLSTONE])
        .battlefield(
            P0,
            &[
                ZHULODOK, CITADEL, CITADEL, CITADEL, CITADEL, CITADEL, CITADEL, CITADEL,
            ],
        )
        .hand(P0, &[ENFORCER])
        .library(P0, &[STONE, FOREST, MILLSTONE])
        .actions(&[
            ME.casts(ENFORCER),
            stack(3),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, STONE),
            stack(3),
            Resolve,
            ME.controls(STONE, 1),
            stack(2),
            Resolve,
            ME.has(Zone::Exile, MILLSTONE, 1),
            ME.chooses(DecisionKind::CastOffer, MILLSTONE),
            Resolve,
            ME.controls(MILLSTONE, 1),
            Resolve,
            ME.controls(ENFORCER, 1),
        ]),
    // See [CR 202.3e](https://yawgatog.com/resources/magic-rules/#R2023e): "X is treated as the
    // number chosen for it while the object is on the stack." Cascade casts its card from exile,
    // so that spell has no cascade though it is colorless with mana value 7.
    Scenario::new("X counts toward the mana value, and the spell cast from exile does not cascade")
        .interaction(&[BALLISTA, ENFORCER])
        .battlefield(
            P0,
            &[
                ZHULODOK, WASTES, WASTES, WASTES, WASTES, WASTES, WASTES, WASTES, WASTES,
            ],
        )
        .hand(P0, &[BALLISTA])
        .library(P0, &[ENFORCER, FOREST])
        .actions(&[
            ME.casts(BALLISTA),
            ME.x(4),
            stack(3),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, ENFORCER),
            stack(3),
            Resolve,
            ME.controls(ENFORCER, 1),
            Resolve,
            Resolve,
            ME.controls(BALLISTA, 1),
        ]),
    Scenario::new("A colorless spell whose X leaves its mana value at 6 does not cascade")
        .interaction(&[BALLISTA, STONE])
        .battlefield(
            P0,
            &[ZHULODOK, WASTES, WASTES, WASTES, WASTES, WASTES, WASTES],
        )
        .hand(P0, &[BALLISTA])
        .library(P0, &[STONE, FOREST])
        .actions(&[
            ME.casts(BALLISTA),
            ME.x(3),
            ME.controls(BALLISTA, 1),
            ME.has(Zone::Library, STONE, 1),
        ]),
    Scenario::new("An opponent's colorless spell with mana value 7 does not cascade")
        .interaction(&[ENFORCER, CITADEL, STONE])
        .permanents(P0, &[Permanent::new(ZHULODOK).tapped()])
        .library(P0, &[FOREST, FOREST])
        .battlefield(P1, &[CITADEL; 7])
        .hand(P1, &[ENFORCER])
        .library(P1, &[STONE, FOREST])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(ENFORCER),
            stack(1),
            Resolve,
            THEM.controls(ENFORCER, 1),
        ]),
    // See [CR 702.140e](https://yawgatog.com/resources/magic-rules/#R702140e): "A mutated permanent
    // has all abilities of each card and token that represents it."
    Scenario::new("The creature mutated over Zhulodok gives both instances of cascade")
        .interaction(&[GEMRAZER, ENFORCER, CITADEL, STONE])
        .battlefield(
            P0,
            &[
                ZHULODOK, FOREST, FOREST, FOREST, CITADEL, CITADEL, CITADEL, CITADEL, CITADEL,
                CITADEL, CITADEL,
            ],
        )
        .hand(P0, &[GEMRAZER, ENFORCER])
        .library(P0, &[STONE, FOREST])
        .actions(&[
            Action::Cast {
                player: P0,
                card: GEMRAZER,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            Resolve,
            ME.yes(),
            ME.casts(ENFORCER),
            stack(3),
        ]),
];
