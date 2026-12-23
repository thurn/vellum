//! Expend triggers ([`vellum_engine::card::TriggerEvent::Expends`]): spending mana to cast
//! spells this turn crosses the threshold N once per turn (see CR 700.14). Mana spent before
//! the permanent entered still counts toward the turn total.

use vellum_engine::state::Zone;
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{P0, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::names;

pub const BRUISER: &str = names::JUNKBLADE_BRUISER;

const TUTOR: &str = names::DEMONIC_TUTOR;
const GROWTH: &str = names::GIANT_GROWTH;
const BOLT: &str = names::LIGHTNING_BOLT;

/// Junkblade Bruiser on the battlefield; casting Demonic Tutor (2), Giant Growth (1) and
/// Lightning Bolt (1) crosses 4 on the Bolt and gives Bruiser +2/+1 once. Casting a second
/// Lightning Bolt later that turn does not trigger expend 4 again.
pub const SCENARIOS: &[Scenario] = &[
    Scenario::new(
        "Demonic Tutor, Giant Growth and Lightning Bolt cross expend 4 on Junkblade Bruiser",
    )
    .interaction(&[TUTOR, GROWTH, BOLT])
    .at(2, P0, TurnStep::PostcombatMain)
    .battlefield(
        P0,
        &[
            BRUISER,
            names::SWAMP,
            names::SWAMP,
            names::FOREST,
            names::MOUNTAIN,
            names::MOUNTAIN,
        ],
    )
    .hand(P0, &[TUTOR, GROWTH, BOLT, BOLT])
    .library(P0, &[names::PLAINS, names::ISLAND])
    .actions(&[
        ME.casts(TUTOR),
        Resolve,
        ME.chooses(DecisionKind::ChooseObject, names::PLAINS),
        ME.pt(BRUISER, 4, 5),
        ME.casts(GROWTH),
        Resolve,
        ME.pt(BRUISER, 7, 8),
        ME.casts(BOLT),
        ME.targets_player(THEM),
        // Expend 4 triggers as the Bolt's cost is paid, so it is above the Bolt on the stack.
        stack(2),
        Resolve,
        ME.pt(BRUISER, 9, 9),
        Resolve,
        // A second Bolt brings mana spent from 4 to 5, which does not cross 4 again.
        ME.casts(BOLT),
        ME.targets_player(THEM),
        stack(1),
        Resolve,
        ME.pt(BRUISER, 9, 9),
        advance_to(3, TurnStep::Upkeep),
        ME.pt(BRUISER, 4, 5),
    ]),
    Scenario::new("Casting Junkblade Bruiser for 5 mana crosses 4 before it enters")
        .interaction(&[BOLT])
        .battlefield(
            P0,
            &[
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::FOREST,
                names::FOREST,
                names::MOUNTAIN,
            ],
        )
        .hand(P0, &[BRUISER, BOLT])
        .actions(&[
            ME.casts(BRUISER),
            Resolve,
            ME.controls(BRUISER, 1),
            ME.pt(BRUISER, 4, 5),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            stack(1),
            Resolve,
            ME.pt(BRUISER, 4, 5),
            ME.has(Zone::Graveyard, BOLT, 1),
        ]),
    // Sacrificing the Petal for the fourth mana leaves the layer results stale in the middle
    // of the payment, where expend 4 is matched.
    Scenario::new("Sacrificing Lotus Petal for the fourth mana expends 4")
        .interaction(&[BOLT, names::LOTUS_PETAL])
        .at(2, P0, TurnStep::PostcombatMain)
        .battlefield(
            P0,
            &[
                BRUISER,
                names::SWAMP,
                names::SWAMP,
                names::FOREST,
                names::LOTUS_PETAL,
            ],
        )
        .hand(P0, &[TUTOR, GROWTH, BOLT])
        .library(P0, &[names::PLAINS, names::ISLAND])
        .actions(&[
            ME.casts(TUTOR),
            Resolve,
            ME.chooses(DecisionKind::ChooseObject, names::PLAINS),
            ME.casts(GROWTH),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(THEM),
            stack(2),
            ME.has(Zone::Graveyard, names::LOTUS_PETAL, 1),
            Resolve,
            ME.pt(BRUISER, 9, 9),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(BRUISER, SCENARIOS)];
