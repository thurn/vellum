//! {S} in costs, and the snow mana spent on a spell ([CR 107.4h]): "the snow mana symbol {S} represents a
//! cost that can be paid with one mana of any type produced by a snow source".
//!
//! [CR 107.4h]: https://yawgatog.com/resources/magic-rules/#R1074h

use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{Action, Assertion, ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const STRIDER: &str = names::BERG_STRIDER;
const YETI: &str = names::FROSTPEAK_YETI;
const GOLEM: &str = names::ICEHIDE_GOLEM;
const TARGET: &str = props::GREEN_CREATURE.card;
/// A spell that Islands pay for, so that its owner gets priority where nothing else can be done.
const OTHER: &str = props::VANILLA.card;
const SNOW: &str = names::SNOW_COVERED_ISLAND;
const ISLAND: &str = names::ISLAND;

/// Berg Strider cast with `lands`, all of which pay for it, and whether its target is still tapped
/// after its controller's next untap step.
const fn strider(
    name: &'static str,
    lands: &'static [&'static str],
    actions: &'static [Action],
) -> Scenario {
    Scenario::new(name)
        .battlefield(P0, lands)
        .hand(P0, &[STRIDER])
        .battlefield(P1, &[TARGET])
        .actions(actions)
}

const fn strider_actions(still_tapped: u8) -> [Action; 7] {
    [
        ME.casts(STRIDER),
        Resolve,
        stack(1),
        Resolve,
        THEM.tapped(TARGET, 1),
        advance_to(2, TurnStep::PrecombatMain),
        THEM.tapped(TARGET, still_tapped),
    ]
}

/// "If {S} was spent to cast this spell": one mana from a snow source is enough, and with none the
/// spell is cast all the same.
pub(super) const SPENT: &[Scenario] = &[
    strider(
        "Berg Strider keeps its target tapped when all its mana is snow mana",
        &[SNOW; 5],
        &strider_actions(1),
    ),
    strider(
        "Berg Strider keeps its target tapped when one snow land pays for it",
        &[SNOW, ISLAND, ISLAND, ISLAND, ISLAND],
        &strider_actions(1),
    ),
    strider(
        "Berg Strider's target untaps when no snow mana was spent",
        &[ISLAND; 5],
        &strider_actions(0),
    ),
];

/// {S} in the cost of an activated ability takes mana from a snow source, and the generic mana beside
/// it any mana.
pub(super) const ACTIVATED: &[Scenario] = &[
    Scenario::new("Frostpeak Yeti's {1}{S} is paid with an Island and a Snow-Covered Island")
        .battlefield(P0, &[YETI, SNOW, ISLAND])
        .actions(&[
            ME.activates(YETI, 0),
            ME.tapped(SNOW, 1),
            ME.tapped(ISLAND, 1),
        ]),
    Scenario::new("Frostpeak Yeti's {1}{S} is not paid with Islands alone")
        .battlefield(P0, &[YETI, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[OTHER])
        .actions(&[ME.can_activate(YETI, false)]),
];

/// {S} in a mana cost.
pub(super) const CAST: &[Scenario] = &[
    Scenario::new("Icehide Golem is cast with a Snow-Covered Island beside an Island")
        .battlefield(P0, &[ISLAND, SNOW])
        .hand(P0, &[GOLEM])
        .actions(&[
            ME.casts(GOLEM),
            stack(1),
            ME.tapped(SNOW, 1),
            ME.tapped(ISLAND, 0),
            Resolve,
            ME.controls(GOLEM, 1),
        ]),
    Scenario::new("Icehide Golem is not cast with Islands alone")
        .battlefield(P0, &[ISLAND, ISLAND])
        .hand(P0, &[GOLEM, OTHER])
        .actions(&[Action::assert(Assertion::CastAvailable {
            player: P0,
            zone: Zone::Hand,
            card: GOLEM,
            available: false,
        })]),
];
