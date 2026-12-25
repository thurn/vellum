//! "Whenever you tap an untapped creature an opponent controls"
//! ([`vellum_card::TriggerEvent::Taps`]): who taps a permanent, which taps count, and "one or
//! more" with "This ability triggers only once each turn."

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use super::multiplayer::{ADELINE, POD, REKI, URZA};
use crate::names::{
    BOND_OF_DISCIPLINE as BOND, FROST_BREATH, HYLDA_OF_THE_ICY_CROWN as HYLDA,
    ICEWROUGHT_SENTRY as SENTRY, ICY_MANIPULATOR as ICY, ISLAND, PLAINS,
    SHARAE_OF_NUMBING_DEPTHS as SHARAE, SOLITARY_SANCTUARY as SANCTUARY, SWAMP,
};
use crate::props;

const THEIRS: &str = props::VANILLA.card;
const OTHER: &str = props::FLIER.card;
const MINE: &str = props::GREEN_CREATURE.card;

/// I choose the mode printed at `index`, counted from 0.
const fn mode(index: u64) -> Action {
    ME.answers(DecisionKind::Mode, Pick::Number { n: index })
}

/// The controller of the ability that taps a permanent taps it (see [CR 608.2c]): "The controller
/// of the spell or ability follows its instructions in the order written." So an opponent who taps
/// their own creature, to attack or with an ability of theirs, triggers nothing of mine. Nor does
/// an instruction to tap a creature that is tapped already (see [CR 701.26a]): "Only untapped
/// permanents can be tapped."
///
/// [CR 608.2c]: https://yawgatog.com/resources/magic-rules/#R6082c
/// [CR 701.26a]: https://yawgatog.com/resources/magic-rules/#R70126a
pub const WHO_TAPS: &[Scenario] = &[
    Scenario::new("My ability taps an opponent's creature and Solitary Sanctuary triggers")
        .interaction(&[ICY])
        .battlefield(P0, &[SANCTUARY, ICY, PLAINS, MINE])
        .battlefield(P1, &[THEIRS])
        .actions(&[
            ME.activates(ICY, 0),
            ME.targets(THEIRS),
            Resolve,
            THEM.tapped(THEIRS, 1),
            stack(1),
            Resolve,
            ME.counters(MINE, CounterKind::PlusOne, 1),
        ]),
    Scenario::new("My ability taps my own creature and Solitary Sanctuary does not trigger")
        .interaction(&[ICY])
        .battlefield(P0, &[SANCTUARY, ICY, PLAINS, MINE])
        .battlefield(P1, &[THEIRS])
        .actions(&[
            ME.activates(ICY, 0),
            ME.targets(MINE),
            Resolve,
            ME.tapped(MINE, 1),
            stack(0),
        ]),
    Scenario::new(
        "An opponent's ability taps their creature and Solitary Sanctuary does not trigger",
    )
    .interaction(&[ICY])
    .at(2, P1, TurnStep::PrecombatMain)
    .battlefield(P0, &[SANCTUARY, MINE])
    .battlefield(P1, &[ICY, PLAINS, THEIRS])
    .actions(&[
        THEM.activates(ICY, 0),
        THEM.targets(THEIRS),
        Resolve,
        THEM.tapped(THEIRS, 1),
        stack(0),
    ]),
    Scenario::new("An opponent's creature attacks and Solitary Sanctuary does not trigger")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[SANCTUARY, MINE])
        .battlefield(P1, &[THEIRS])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(THEIRS),
            advance_to(2, TurnStep::DeclareAttackers),
            THEM.tapped(THEIRS, 1),
            stack(0),
            ME.counters(MINE, CounterKind::PlusOne, 0),
        ]),
    Scenario::new("Solitary Sanctuary stuns a tapped creature, which nobody taps")
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, MINE])
        .permanents(P1, &[Permanent::new(THEIRS).tapped()])
        .hand(P0, &[SANCTUARY])
        .actions(&[
            ME.casts(SANCTUARY),
            Resolve,
            Resolve,
            THEM.counters(THEIRS, CounterKind::Stun, 1),
            stack(0),
        ]),
];

/// An ability that triggers when one creature is tapped triggers for each (see [CR 603.2c]): "An
/// ability triggers only once each time its trigger event occurs. However, it can trigger
/// repeatedly if one event contains multiple occurrences."
///
/// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
pub const EACH_CREATURE: &[Scenario] = &[
    Scenario::new("Icewrought Sentry grows for the creature that its own attack taps")
        .battlefield(P0, &[SENTRY, ISLAND, ISLAND])
        .battlefield(P1, &[THEIRS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SENTRY),
            Resolve,
            ME.yes(),
            Resolve,
            THEM.tapped(THEIRS, 1),
            Resolve,
            ME.pt(SENTRY, 4, 4),
        ]),
    Scenario::new("Icewrought Sentry grows once for each creature that one spell taps")
        .interaction(&[BOND])
        .battlefield(P0, &[SENTRY, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
        .battlefield(P1, &[THEIRS, OTHER])
        .hand(P0, &[BOND])
        .actions(&[
            ME.casts(BOND),
            Resolve,
            ME.chooses(DecisionKind::TriggerOrder, SENTRY),
            stack(2),
            Resolve,
            Resolve,
            ME.pt(SENTRY, 6, 5),
        ]),
];

/// "This ability triggers only once each turn", however many creatures are tapped at once,
/// whichever opponents control them, and however often I tap one more.
pub const ONCE_EACH_TURN: &[Scenario] = &[
    Scenario::new("Sharae's own ability taps a creature and draws a card")
        .battlefield(P0, &[PLAINS, PLAINS, ISLAND, ISLAND])
        .battlefield(P1, &[THEIRS])
        .hand(P0, &[SHARAE])
        .library(P0, &[SWAMP, SWAMP])
        .actions(&[
            ME.casts(SHARAE),
            Resolve,
            Resolve,
            THEM.counters(THEIRS, CounterKind::Stun, 1),
            Resolve,
            ME.has(Zone::Hand, SWAMP, 1),
        ]),
    Scenario::new("Sharae draws one card for two creatures tapped at once")
        .interaction(&[BOND])
        .battlefield(P0, &[SHARAE, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
        .battlefield(P1, &[THEIRS, OTHER])
        .hand(P0, &[BOND])
        .library(P0, &[SWAMP, SWAMP, SWAMP])
        .actions(&[
            ME.casts(BOND),
            Resolve,
            stack(1),
            Resolve,
            ME.has(Zone::Hand, SWAMP, 1),
        ]),
    Scenario::new("Sharae draws no card for a second creature tapped later in the turn")
        .interaction(&[ICY])
        .battlefield(P0, &[SHARAE, ICY, ICY, PLAINS, PLAINS])
        .battlefield(P1, &[THEIRS, OTHER])
        .library(P0, &[SWAMP, SWAMP, SWAMP])
        .actions(&[
            ME.activates(ICY, 0),
            ME.targets(THEIRS),
            Resolve,
            Resolve,
            ME.has(Zone::Hand, SWAMP, 1),
            ME.activates(ICY, 0),
            ME.targets(OTHER),
            Resolve,
            THEM.tapped(OTHER, 1),
            stack(0),
            ME.has(Zone::Hand, SWAMP, 1),
        ]),
    POD.titled("Sharae draws one card for creatures of two opponents tapped at once")
        .interaction(&[BOND, ADELINE, URZA, REKI])
        .battlefield(P0, &[SHARAE, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
        .battlefield(P1, &[THEIRS])
        .battlefield(P2, &[OTHER])
        .hand(P0, &[BOND])
        .library(P0, &[SWAMP, SWAMP, SWAMP])
        .actions(&[
            ME.casts(BOND),
            Resolve,
            Player(P1).tapped(THEIRS, 1),
            Player(P2).tapped(OTHER, 1),
            stack(1),
            Resolve,
            ME.has(Zone::Hand, SWAMP, 1),
        ]),
];

/// Hylda and an Icy Manipulator, with mana for it and {1} more.
const fn hylda(title: &'static str) -> Scenario {
    Scenario::new(title)
        .interaction(&[ICY])
        .battlefield(P0, &[HYLDA, ICY, PLAINS, PLAINS, MINE])
        .battlefield(P1, &[THEIRS])
        .library(P0, &[SWAMP, SWAMP, ISLAND])
}

/// "You may pay {1}. When you do, choose one —": the mode of the reflexive ability is chosen as it
/// is put on the stack, after the payment (see [CR 700.2b]): "The controller of a modal triggered
/// ability chooses the mode(s) as part of putting that ability on the stack."
///
/// [CR 700.2b]: https://yawgatog.com/resources/magic-rules/#R7002b
pub const PAID_FOR_A_MODE: &[Scenario] = &[
    hylda("Hylda's controller pays for a 4/4 Elemental").actions(&[
        ME.activates(ICY, 0),
        ME.targets(THEIRS),
        Resolve,
        Resolve,
        ME.yes(),
        mode(0),
        stack(1),
        Resolve,
        ME.token_pt("Elemental Token", 4, 4),
    ]),
    hylda("Hylda's controller pays for a counter on each of their creatures").actions(&[
        ME.activates(ICY, 0),
        ME.targets(THEIRS),
        Resolve,
        Resolve,
        ME.yes(),
        mode(1),
        Resolve,
        ME.counters(HYLDA, CounterKind::PlusOne, 1),
        ME.counters(MINE, CounterKind::PlusOne, 1),
        THEM.counters(THEIRS, CounterKind::PlusOne, 0),
    ]),
    hylda("Hylda's controller pays to scry 2 and draw a card").actions(&[
        ME.activates(ICY, 0),
        ME.targets(THEIRS),
        Resolve,
        Resolve,
        ME.yes(),
        mode(2),
        Resolve,
        ME.done_picking(),
        ME.has(Zone::Hand, SWAMP, 1),
    ]),
    hylda("Hylda's controller declines to pay and chooses no mode").actions(&[
        ME.activates(ICY, 0),
        ME.targets(THEIRS),
        Resolve,
        Resolve,
        ME.no(),
        stack(0),
        ME.controls("Elemental Token", 0),
    ]),
    Scenario::new("Two creatures tapped at once give Hylda two payments and two choices")
        .interaction(&[FROST_BREATH])
        .battlefield(P0, &[HYLDA, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[THEIRS, OTHER])
        .hand(P0, &[FROST_BREATH])
        .actions(&[
            ME.casts(FROST_BREATH),
            ME.target_count(2),
            ME.targets(THEIRS),
            ME.targets(OTHER),
            Resolve,
            ME.chooses(DecisionKind::TriggerOrder, HYLDA),
            stack(2),
            Resolve,
            ME.yes(),
            mode(0),
            Resolve,
            ME.controls("Elemental Token", 1),
            Resolve,
            ME.yes(),
            mode(1),
            Resolve,
            ME.counters(HYLDA, CounterKind::PlusOne, 1),
            ME.token_pt("Elemental Token", 5, 5),
        ]),
];

/// This module's scenarios by the card that has the ability, which the oracles play as that
/// card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (SANCTUARY, WHO_TAPS),
    (SENTRY, EACH_CREATURE),
    (SHARAE, ONCE_EACH_TURN),
    (HYLDA, PAID_FOR_A_MODE),
];
