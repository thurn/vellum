//! Rules-library scenarios for a permission that lasts "until the end of your next turn"
//! (CR 514.2): it ends in the cleanup step of its controller's next turn, as "until end of
//! turn" effects end then, so a card it lets its controller play can be played through that
//! turn and not after it.

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, advance_to};

use crate::{names, props};

const PATHMAKER: &str = names::ALANIAS_PATHMAKER;

/// The creature on top of the library, which Alania's Pathmaker exiles, costs {1}{U}. The
/// cards under it cost {W}, which nothing of player 0's makes, so the only spell player 0 can
/// cast is the exiled creature, while the permission lasts.
const fn start(name: &'static str) -> Scenario {
    Scenario::new(name)
        .hand(P0, &[PATHMAKER])
        .battlefield(
            P0,
            &[
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .library(
            P0,
            &[props::VANILLA.card, names::OUST, names::OUST, names::OUST],
        )
        .library(P1, &[names::ISLAND; 4])
}

/// Cast in its controller's first turn, the Pathmaker exiles the creature, which its
/// controller may cast in their next turn, the third, and not after that turn ends.
pub const NEXT_TURN: &[Scenario] = &[
    start("A card exiled until the end of your next turn can be played in that turn").actions(&[
        ME.casts(PATHMAKER),
        Resolve,
        Resolve,
        ME.has(Zone::Exile, props::VANILLA.card, 1),
        advance_to(3, TurnStep::PrecombatMain),
        ME.casts(props::VANILLA.card),
        Resolve,
        ME.controls(props::VANILLA.card, 1),
    ]),
    start("A card exiled until the end of your next turn can't be played after it").actions(&[
        ME.casts(PATHMAKER),
        Resolve,
        Resolve,
        advance_to(3, TurnStep::PrecombatMain),
        // To pass or cast the exiled creature.
        ME.deciding(DecisionKind::Priority, 2),
        advance_to(3, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.done_attacking(),
        advance_to(5, TurnStep::PrecombatMain),
        // Only pass: the permission ended in the third turn's cleanup step.
        ME.deciding(DecisionKind::Priority, 1),
        ME.has(Zone::Exile, props::VANILLA.card, 1),
    ]),
];
