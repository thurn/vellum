//! A creature whose own abilities set its creature types one after another, Warden of the First
//! Tree. Each sets them anew ([CR 205.1b]), the later timestamp decides ([CR 613.7]), and an
//! ability that asks for a type asks as it resolves ([CR 608.2c]).
//!
//! [CR 205.1b]: https://yawgatog.com/resources/magic-rules/#R2051b
//! [CR 608.2c]: https://yawgatog.com/resources/magic-rules/#R6082c
//! [CR 613.7]: https://yawgatog.com/resources/magic-rules/#R6137

use vellum_card::{CounterKind, Subtype};
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const WARDEN: &str = names::WARDEN_OF_THE_FIRST_TREE;
/// "Until end of turn, target creature becomes a blue Serpent with base power and toughness 4/4."
const SERPENT: &str = names::STARTLING_DEVELOPMENT;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;

const SUCCESSIVE: &[Scenario] = &[
    Scenario::new("the second ability does nothing until the first has made a Warrior")
        .battlefield(
            P0,
            &[WARDEN, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS],
        )
        .actions(&[
            ME.activates(WARDEN, 1),
            Resolve,
            ME.has_subtype(WARDEN, Subtype::Spirit, false),
            ME.has_subtype(WARDEN, Subtype::Warrior, false),
            ME.pt(WARDEN, 1, 1),
            ME.activates(WARDEN, 0),
            Resolve,
            ME.has_subtype(WARDEN, Subtype::Human, true),
            ME.has_subtype(WARDEN, Subtype::Warrior, true),
            ME.has_subtype(WARDEN, Subtype::Spirit, false),
            ME.creature(WARDEN, true),
            ME.pt(WARDEN, 3, 3),
        ]),
    Scenario::new("the first ability again takes Spirit away and leaves trample and lifelink")
        .battlefield(
            P0,
            &[
                WARDEN, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS,
                PLAINS, PLAINS, PLAINS, PLAINS, PLAINS,
            ],
        )
        .battlefield(P1, &[props::GREEN_CREATURE.card])
        .actions(&[
            ME.activates(WARDEN, 0),
            Resolve,
            ME.activates(WARDEN, 1),
            Resolve,
            ME.has_subtype(WARDEN, Subtype::Human, true),
            ME.has_subtype(WARDEN, Subtype::Spirit, true),
            ME.has_subtype(WARDEN, Subtype::Warrior, true),
            ME.activates(WARDEN, 0),
            Resolve,
            ME.has_subtype(WARDEN, Subtype::Spirit, false),
            ME.has_subtype(WARDEN, Subtype::Warrior, true),
            // No longer a Spirit, so the third ability does nothing.
            ME.activates(WARDEN, 2),
            Resolve,
            ME.counters(WARDEN, CounterKind::PlusOne, 0),
            ME.pt(WARDEN, 3, 3),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(WARDEN),
            THEM.chooses(DecisionKind::Blocker, props::GREEN_CREATURE.card),
            advance_to(1, TurnStep::PostcombatMain),
            // One point tramples over the 2/2, and all three are gained.
            THEM.life(19),
            ME.life(23),
        ]),
    Scenario::new("five counters stay when the first ability sets the base again")
        .battlefield(
            P0,
            &[
                WARDEN, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS,
                PLAINS, PLAINS, PLAINS, PLAINS, PLAINS,
            ],
        )
        .actions(&[
            ME.activates(WARDEN, 0),
            Resolve,
            ME.activates(WARDEN, 1),
            Resolve,
            ME.activates(WARDEN, 2),
            Resolve,
            ME.pt(WARDEN, 8, 8),
            ME.activates(WARDEN, 0),
            Resolve,
            ME.counters(WARDEN, CounterKind::PlusOne, 5),
            ME.pt(WARDEN, 8, 8),
        ]),
    Scenario::new("a Spirit no longer as the third ability resolves gets no counters")
        .interaction(&[SERPENT])
        .hand(P1, &[SERPENT])
        .battlefield(
            P0,
            &[
                WARDEN, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS,
                PLAINS, PLAINS, PLAINS,
            ],
        )
        .battlefield(P1, &[ISLAND, ISLAND, props::GREEN_CREATURE.card])
        .actions(&[
            ME.activates(WARDEN, 0),
            Resolve,
            ME.activates(WARDEN, 1),
            Resolve,
            ME.activates(WARDEN, 2),
            THEM.casts(SERPENT),
            THEM.targets(WARDEN),
            // The third ability follows at once, with nothing for either player to do before it.
            Resolve,
            ME.has_subtype(WARDEN, Subtype::Spirit, false),
            stack(0),
            ME.counters(WARDEN, CounterKind::PlusOne, 0),
            ME.pt(WARDEN, 4, 4),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::Upkeep),
            // The effect of the second ability has no duration.
            ME.has_subtype(WARDEN, Subtype::Spirit, true),
            ME.pt(WARDEN, 3, 3),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as that card's
/// ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(WARDEN, SUCCESSIVE)];
