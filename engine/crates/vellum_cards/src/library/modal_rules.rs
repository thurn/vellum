//! A mode of a spell that changes the rules for a turn ([CR 700.2]): "Each of those options is a
//! mode." Only the mode that was chosen starts its rule change.
//!
//! [CR 700.2]: https://yawgatog.com/resources/magic-rules/#R7002

use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

const SCHEME: &str = names::JAILBREAK_SCHEME;
const ATARKA: &str = names::ATARKAS_COMMAND;
const DROMOKA: &str = names::DROMOKAS_COMMAND;
const OJUTAI: &str = names::OJUTAIS_COMMAND;
const CREATURE: &str = props::VANILLA.card;
const BLOCKER: &str = props::GREEN_CREATURE.card;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;
const BEARS: &str = names::GRIZZLY_BEARS;
const ELVES: &str = names::LLANOWAR_ELVES;
const BOLT: &str = names::LIGHTNING_BOLT;
const MURDER: &str = names::MURDER;
const BOND: &str = names::ELEMENTAL_BOND;
const REVITALIZE: &str = names::REVITALIZE;
const SERPOPARD: &str = names::PROWLING_SERPOPARD;

/// Player 0 chooses the mode printed at `index`, counted from 0.
const fn mode(index: u64) -> Action {
    ME.answers(DecisionKind::Mode, Pick::Number { n: index })
}

/// "Put a +1/+1 counter on target creature. It can't be blocked this turn."
const UNBLOCKABLE: &[Scenario] = &[
    Scenario::new("The mode that was chosen keeps its target from being blocked")
        .battlefield(P0, &[CREATURE, ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[BLOCKER])
        .hand(P0, &[SCHEME])
        .actions(&[
            ME.casts(SCHEME),
            mode(0),
            ME.targets(CREATURE),
            Resolve,
            ME.counters(CREATURE, CounterKind::PlusOne, 1),
            ME.passes(),
            ME.attacks_with(CREATURE),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
        ]),
    Scenario::new("The rule change ends with the turn")
        .battlefield(P0, &[CREATURE, ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[BLOCKER])
        .hand(P0, &[SCHEME])
        .library(P0, &[ISLAND; 5])
        .library(P1, &[ISLAND; 5])
        .actions(&[
            ME.casts(SCHEME),
            mode(0),
            ME.targets(CREATURE),
            Resolve,
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.passes(),
            THEM.done_attacking(),
            advance_to(3, TurnStep::PrecombatMain),
            ME.passes(),
            ME.attacks_with(CREATURE),
            THEM.chooses(DecisionKind::Blocker, BLOCKER),
        ]),
    // The Island in hand keeps the main phase open once the stack is empty.
    Scenario::new("With both modes each has its own target")
        .battlefield(
            P0,
            &[CREATURE, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND],
        )
        .battlefield(P1, &[BLOCKER])
        .library(P1, &[ISLAND, ISLAND, ISLAND])
        .hand(P0, &[SCHEME, ISLAND])
        .actions(&[
            ME.casts(SCHEME),
            mode(0),
            mode(1),
            ME.targets(CREATURE),
            ME.targets(BLOCKER),
            Resolve,
            THEM.yes(),
            ME.counters(CREATURE, CounterKind::PlusOne, 1),
            THEM.controls(BLOCKER, 0),
            THEM.library_top(&[BLOCKER, ISLAND]),
        ]),
];

const ATARKA_SETUP: Scenario = Scenario::setup()
    .battlefield(P0, &[MOUNTAIN, FOREST, BEARS])
    .hand(P0, &[ATARKA, FOREST]);

const ATARKA_SCENARIOS: &[Scenario] = &[
    ATARKA_SETUP
        .titled("Atarka's Command modes 0 and 1 block opponent life gain and deal 3 damage")
        .interaction(&[REVITALIZE])
        .battlefield(P1, &[PLAINS, PLAINS])
        .hand(P1, &[REVITALIZE])
        .library(P1, &[PLAINS, PLAINS])
        .actions(&[
            ME.casts(ATARKA),
            mode(0),
            mode(1),
            Resolve,
            THEM.life(17),
            ME.passes(),
            THEM.casts(REVITALIZE),
            THEM.life(17),
        ]),
    ATARKA_SETUP
        .titled("Atarka's Command modes 0 and 2 block life gain and put a land into play")
        .interaction(&[REVITALIZE])
        .battlefield(P1, &[PLAINS, PLAINS])
        .hand(P1, &[REVITALIZE])
        .library(P1, &[PLAINS, PLAINS])
        .actions(&[
            ME.casts(ATARKA),
            mode(0),
            mode(2),
            Resolve,
            ME.chooses(DecisionKind::ChooseUpTo, FOREST),
            ME.controls(FOREST, 2),
            THEM.casts(REVITALIZE),
            THEM.life(20),
        ]),
    ATARKA_SETUP
        .titled("Atarka's Command modes 0 and 3 block life gain and boost creatures")
        .interaction(&[REVITALIZE])
        .battlefield(P1, &[PLAINS, PLAINS])
        .hand(P1, &[REVITALIZE])
        .library(P1, &[PLAINS, PLAINS])
        .actions(&[
            ME.casts(ATARKA),
            mode(0),
            mode(3),
            Resolve,
            ME.passes(),
            THEM.casts(REVITALIZE),
            THEM.life(20),
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
        ]),
    ATARKA_SETUP
        .titled("Atarka's Command modes 1 and 2 deal 3 damage and put a land into play")
        .actions(&[
            ME.casts(ATARKA),
            mode(1),
            mode(2),
            Resolve,
            ME.chooses(DecisionKind::ChooseUpTo, FOREST),
            ME.controls(FOREST, 2),
            THEM.life(17),
        ]),
    ATARKA_SETUP
        .titled("Atarka's Command modes 1 and 3 deal 3 damage and boost creatures")
        .actions(&[
            ME.casts(ATARKA),
            mode(1),
            mode(3),
            Resolve,
            THEM.life(17),
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(14),
        ]),
    ATARKA_SETUP
        .titled("Atarka's Command modes 2 and 3 put a land into play and boost creatures")
        .actions(&[
            ME.casts(ATARKA),
            mode(2),
            mode(3),
            Resolve,
            ME.chooses(DecisionKind::ChooseUpTo, FOREST),
            ME.controls(FOREST, 2),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
        ]),
    ATARKA_SETUP
        .titled("Atarka's Command land mode is optional")
        .actions(&[
            ME.casts(ATARKA),
            mode(1),
            mode(2),
            Resolve,
            ME.answers(DecisionKind::ChooseUpTo, Pick::Done),
            ME.controls(FOREST, 1),
            THEM.life(17),
        ]),
];

const DROMOKA_SETUP: Scenario = Scenario::setup()
    .battlefield(P0, &[FOREST, PLAINS, BEARS])
    .hand(P0, &[DROMOKA]);

const DROMOKA_SCENARIOS: &[Scenario] = &[
    DROMOKA_SETUP
        .titled("Dromoka's Command modes 0 and 1 prevent spell damage and force sacrifice")
        .interaction(&[BOLT, BOND])
        .battlefield(P1, &[MOUNTAIN, BOND])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            ME.casts(DROMOKA),
            mode(0),
            mode(1),
            ME.targets_player(THEM),
            Resolve,
            THEM.controls(BOND, 0),
            Resolve,
            ME.life(20),
            THEM.has(Zone::Graveyard, BOLT, 1),
        ]),
    DROMOKA_SETUP
        .titled("Dromoka's Command modes 0 and 2 prevent spell damage and add a counter")
        .interaction(&[BOLT])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            ME.casts(DROMOKA),
            mode(0),
            mode(2),
            Resolve,
            ME.counters(BEARS, CounterKind::PlusOne, 1),
            Resolve,
            ME.life(20),
            THEM.has(Zone::Graveyard, BOLT, 1),
        ]),
    DROMOKA_SETUP
        .titled("Dromoka's Command modes 0 and 3 prevent spell damage and fight")
        .interaction(&[BOLT, ELVES])
        .battlefield(P1, &[MOUNTAIN, ELVES])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            ME.casts(DROMOKA),
            mode(0),
            mode(3),
            Resolve,
            THEM.controls(ELVES, 0),
            Resolve,
            ME.life(20),
            THEM.has(Zone::Graveyard, BOLT, 1),
        ]),
    DROMOKA_SETUP
        .titled("Dromoka's Command modes 1 and 2 sacrifice enchantment and add a counter")
        .interaction(&[BOND])
        .battlefield(P1, &[BOND])
        .actions(&[
            ME.casts(DROMOKA),
            ME.deciding(DecisionKind::Mode, 2),
            mode(1),
            ME.targets_player(THEM),
            THEM.controls(BOND, 0),
            ME.counters(BEARS, CounterKind::PlusOne, 1),
        ]),
    DROMOKA_SETUP
        .titled("Dromoka's Command modes 1 and 3 sacrifice enchantment and fight")
        .interaction(&[BOND, ELVES])
        .battlefield(P1, &[BOND, ELVES])
        .actions(&[
            ME.casts(DROMOKA),
            mode(1),
            mode(3),
            ME.targets_player(THEM),
            Resolve,
            THEM.controls(BOND, 0),
            THEM.controls(ELVES, 0),
        ]),
    Scenario::new("Dromoka's Command modes 2 and 3 share a target so counter saves the fighter")
        .battlefield(P0, &[FOREST, PLAINS, BEARS])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[DROMOKA])
        .actions(&[
            ME.casts(DROMOKA),
            mode(2),
            mode(3),
            ME.targets(BEARS),
            Resolve,
            ME.counters(BEARS, CounterKind::PlusOne, 1),
            ME.controls(BEARS, 1),
            THEM.controls(BEARS, 0),
        ]),
    Scenario::new("Dromoka's Command keeps the counter if a fight target is removed in response")
        .interaction(&[MURDER, ELVES])
        .battlefield(P0, &[FOREST, PLAINS, BEARS])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP, ELVES])
        .hand(P0, &[DROMOKA])
        .hand(P1, &[MURDER])
        .actions(&[
            ME.casts(DROMOKA),
            mode(2),
            mode(3),
            ME.targets(BEARS),
            THEM.casts(MURDER),
            THEM.targets(ELVES),
            Resolve,
            THEM.controls(ELVES, 0),
            ME.counters(BEARS, CounterKind::PlusOne, 1),
            ME.controls(BEARS, 1),
        ]),
];

const OJUTAI_SETUP: Scenario = Scenario::setup()
    .battlefield(P0, &[ISLAND, ISLAND, PLAINS, PLAINS])
    .graveyard(P0, &[BEARS])
    .library(P0, &[ISLAND, ISLAND])
    .hand(P0, &[OJUTAI]);

const OJUTAI_SCENARIOS: &[Scenario] = &[
    OJUTAI_SETUP
        .titled("Ojutai's Command modes 0 and 1 return a creature and gain 4 life")
        .actions(&[
            ME.casts(OJUTAI),
            mode(0),
            mode(1),
            Resolve,
            ME.controls(BEARS, 1),
            ME.life(24),
        ]),
    OJUTAI_SETUP
        .titled("Ojutai's Command modes 0 and 2 return a creature and counter a creature spell")
        .at(1, P1, TurnStep::PrecombatMain)
        .battlefield(P1, &[FOREST, FOREST])
        .hand(P1, &[BEARS])
        .actions(&[
            THEM.casts(BEARS),
            ME.casts(OJUTAI),
            mode(0),
            mode(2),
            ME.controls(BEARS, 1),
            THEM.controls(BEARS, 0),
        ]),
    OJUTAI_SETUP
        .titled("Ojutai's Command modes 0 and 3 return a creature and draw a card")
        .actions(&[
            ME.casts(OJUTAI),
            mode(0),
            mode(3),
            Resolve,
            ME.controls(BEARS, 1),
            ME.has_cards(Zone::Hand, 1),
        ]),
    OJUTAI_SETUP
        .titled("Ojutai's Command modes 1 and 2 gain 4 life and counter a creature spell")
        .at(1, P1, TurnStep::PrecombatMain)
        .battlefield(P1, &[FOREST, FOREST])
        .hand(P1, &[BEARS])
        .actions(&[
            THEM.casts(BEARS),
            ME.casts(OJUTAI),
            mode(1),
            mode(2),
            ME.life(24),
            THEM.controls(BEARS, 0),
        ]),
    OJUTAI_SETUP
        .titled("Ojutai's Command modes 1 and 3 gain 4 life and draw a card")
        .actions(&[
            ME.casts(OJUTAI),
            mode(1),
            mode(3),
            Resolve,
            ME.life(24),
            ME.has_cards(Zone::Hand, 1),
        ]),
    OJUTAI_SETUP
        .titled("Ojutai's Command modes 2 and 3 counter a creature spell and draw a card")
        .at(1, P1, TurnStep::PrecombatMain)
        .battlefield(P1, &[FOREST, FOREST])
        .hand(P1, &[BEARS, ISLAND])
        .actions(&[
            THEM.casts(BEARS),
            ME.casts(OJUTAI),
            mode(2),
            mode(3),
            ME.has_cards(Zone::Hand, 1),
            THEM.controls(BEARS, 0),
        ]),
    OJUTAI_SETUP
        .titled("Ojutai's Command still draws when the creature spell can't be countered")
        .interaction(&[SERPOPARD])
        .at(1, P1, TurnStep::PrecombatMain)
        .battlefield(P1, &[FOREST, FOREST, FOREST])
        .hand(P1, &[SERPOPARD])
        .actions(&[
            THEM.casts(SERPOPARD),
            ME.casts(OJUTAI),
            mode(2),
            mode(3),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
            THEM.controls(SERPOPARD, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (SCHEME, UNBLOCKABLE),
    (ATARKA, ATARKA_SCENARIOS),
    (DROMOKA, DROMOKA_SCENARIOS),
    (OJUTAI, OJUTAI_SCENARIOS),
];
