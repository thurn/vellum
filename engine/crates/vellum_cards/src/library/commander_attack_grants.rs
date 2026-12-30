//! Abilities that "commander creatures you own" have, which read who the commander attacks or
//! damages, or what you cast first each turn. The grant follows who owns the commander, and "you"
//! in the granted ability is who controls it now ([CR 109.5]). "If no opponent has more life than
//! that player" is checked as the ability triggers and again as it resolves ([CR 603.4]).
//!
//! [CR 109.5]: https://yawgatog.com/resources/magic-rules/#R1095
//! [CR 603.4]: https://yawgatog.com/resources/magic-rules/#R6034

use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{Action, GameFormat, P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{ME, Permanent, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const ACOLYTE: &str = names::ACOLYTE_OF_BAHAMUT;
const AGENT: &str = names::AGENT_OF_THE_SHADOW_THIEVES;
const ARTISAN: &str = names::GUILD_ARTISAN;
const OUTLANDER: &str = names::HARDY_OUTLANDER;
const ENTERTAINER: &str = names::POPULAR_ENTERTAINER;
const SAILOR: &str = names::SWORD_COAST_SAILOR;
const SOLDIERS: &str = names::VETERAN_SOLDIER;

const BOLT: &str = names::LIGHTNING_BOLT;
const THREATEN: &str = names::THREATEN;
const DRAGON: &str = names::SHIVAN_DRAGON;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;

/// Player 0's commander, a 2/1, and the commanders of players 1 (a 3/1 flier) and 2 (a 2/2).
const MINE: &str = props::VANILLA.card;
const THEIRS: &str = props::FLIER.card;
const THIRDS: &str = props::GREEN_CREATURE.card;
/// A 3/3 with no abilities, and an artifact creature with 0 power.
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;
const THOPTER: &str = props::COLORLESS_CREATURE.card;
const WALKER: &str = props::PLANESWALKER.card;
const BEAR: &str = names::GRIZZLY_BEARS;

const TREASURE: &str = "Treasure Token";
const SOLDIER: &str = "Soldier Token";
const THIRD: Player = Player(P2);

const ATTACKS_THEM: Action = ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 });
const ATTACKS_THIRD: Action = ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P2 });

/// A three-seat Commander game in player 0's first main phase, with everyone at 40 life.
const POD: Scenario = Scenario::new("pod")
    .seats(3)
    .format(GameFormat::Commander)
    .at(1, P0, TurnStep::PrecombatMain)
    .commander(P0, MINE)
    .command_zone(P1, &[THEIRS])
    .command_zone(P2, &[THIRDS])
    .library(P0, &[FOREST; 8])
    .library(P1, &[FOREST; 8])
    .library(P2, &[FOREST; 8]);

const ARTISANS: &[Scenario] = &[
    POD.titled("Guild Artisan makes Treasures when the attacked player ties for the most life")
        .battlefield(P0, &[MINE, ARTISAN])
        .actions(&[
            ME.attacks_with(MINE),
            ATTACKS_THEM,
            stack(1),
            Resolve,
            ME.controls(TREASURE, 2),
        ]),
    POD.titled("Guild Artisan ignores the attacker's own life total")
        .battlefield(P0, &[MINE, ARTISAN])
        .life(P0, 90)
        .actions(&[
            ME.attacks_with(MINE),
            ATTACKS_THEM,
            Resolve,
            ME.controls(TREASURE, 2),
        ]),
    POD.titled("Guild Artisan does not trigger while another opponent has more life")
        .battlefield(P0, &[MINE, ARTISAN])
        .life(P2, 41)
        .actions(&[
            ME.attacks_with(MINE),
            ATTACKS_THEM,
            stack(0),
            ME.controls(TREASURE, 0),
        ]),
    POD.titled("Guild Artisan checks the life totals again as it resolves")
        .interaction(&[BOLT])
        .battlefield(P0, &[MINE, ARTISAN, MOUNTAIN])
        .hand(P0, &[BOLT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(MINE),
            ATTACKS_THEM,
            stack(1),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(37),
            Resolve,
            ME.controls(TREASURE, 0),
        ]),
    POD.titled("Guild Artisan does not trigger for an attack on a planeswalker")
        .battlefield(P0, &[MINE, ARTISAN])
        .battlefield(P1, &[WALKER])
        .actions(&[
            ME.attacks_with(MINE),
            ME.chooses(DecisionKind::AttackTarget, WALKER),
            stack(0),
        ]),
    // "You" is who controls the stolen commander, and its owner is among that player's opponents.
    POD.titled("a stolen commander keeps its owner's Guild Artisan and makes your Treasures")
        .interaction(&[THREATEN])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .command_zone(P0, &[MINE])
        .command_zone(P1, &[])
        .commander(P1, THEIRS)
        .battlefield(P1, &[ARTISAN, THEIRS])
        .hand(P0, &[THREATEN])
        .actions(&[
            ME.casts(THREATEN),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(THEIRS),
            ATTACKS_THIRD,
            Resolve,
            ME.controls(TREASURE, 2),
            THEM.controls(TREASURE, 0),
        ]),
];

const AGENTS: &[Scenario] = &[POD
    .titled("Agent of the Shadow Thieves puts a counter on each commander that attacks")
    .commander(P0, THOPTER)
    .battlefield(P0, &[MINE, THOPTER, AGENT])
    .actions(&[
        ME.attacks_with(MINE),
        ATTACKS_THEM,
        ME.attacks_with(THOPTER),
        ATTACKS_THIRD,
        ME.chooses(DecisionKind::TriggerOrder, MINE),
        stack(2),
        Resolve,
        Resolve,
        ME.counters(MINE, CounterKind::PlusOne, 1),
        ME.counters(THOPTER, CounterKind::PlusOne, 1),
        ME.pt(MINE, 3, 2),
    ])];

const OUTLANDERS: &[Scenario] = &[POD
    .titled("Hardy Outlander gives another creature the commander's power")
    .battlefield(P0, &[MINE, OUTLANDER, WOLF, THOPTER])
    .actions(&[
        ME.attacks_with(MINE),
        ATTACKS_THEM,
        ME.done_attacking(),
        // The commander itself is no target.
        ME.deciding(DecisionKind::Target, 2),
        ME.targets(WOLF),
        Resolve,
        ME.pt(WOLF, 5, 5),
        ME.pt(MINE, 2, 1),
    ])];

const ENTERTAINERS: &[Scenario] = &[POD
    .titled("Popular Entertainer goads a creature of the damaged player alone")
    .battlefield(P0, &[MINE, ENTERTAINER, WOLF])
    .permanents(
        P1,
        &[
            Permanent::new(BEAR).tapped(),
            Permanent::new(THOPTER).tapped(),
        ],
    )
    .actions(&[
        ME.attacks_with(MINE),
        ATTACKS_THEM,
        ME.done_attacking(),
        ME.deciding(DecisionKind::Target, 2),
        ME.targets(BEAR),
        Resolve,
        advance_to(2, TurnStep::BeginningOfCombat),
        THEM.passes(),
        THEM.attacks_with(BEAR),
        THEM.done_attacking(),
        advance_to(2, TurnStep::PostcombatMain),
        ME.life(40),
        THIRD.life(38),
    ])];

const SAILORS: &[Scenario] = &[POD
    .titled("Sword Coast Sailor's commander can't be blocked")
    .battlefield(P0, &[MINE, SAILOR])
    .battlefield(P1, &[WOLF])
    .actions(&[
        ME.attacks_with(MINE),
        ATTACKS_THEM,
        Resolve,
        advance_to(1, TurnStep::PostcombatMain),
        THEM.life(38),
    ])];

const VETERANS: &[Scenario] = &[POD
    .titled("Veteran Soldier's tokens attack each opponent")
    .battlefield(P0, &[MINE, SOLDIERS])
    .actions(&[
        ME.attacks_with(MINE),
        ATTACKS_THEM,
        Resolve,
        ME.controls(SOLDIER, 2),
        ME.attacking(SOLDIER, 2),
        ME.tapped(SOLDIER, 2),
        advance_to(1, TurnStep::PostcombatMain),
        THEM.life(37),
        THIRD.life(39),
    ])];

const ACOLYTES: &[Scenario] = &[
    POD.titled("Acolyte of Bahamut reduces only the first Dragon spell each turn")
        .interaction(&[DRAGON])
        .battlefield(
            P0,
            &[
                MINE, ACOLYTE, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
                MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .hand(P0, &[DRAGON, DRAGON])
        .actions(&[
            ME.casts(DRAGON),
            Resolve,
            ME.tapped(MOUNTAIN, 4),
            ME.casts(DRAGON),
            Resolve,
            ME.tapped(MOUNTAIN, 10),
        ]),
    POD.titled("two commanders with Acolyte of Bahamut's ability reduce it twice")
        .interaction(&[DRAGON])
        .commander(P0, THOPTER)
        .battlefield(P0, &[MINE, THOPTER, ACOLYTE, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[DRAGON])
        .actions(&[
            ME.casts(DRAGON),
            Resolve,
            ME.tapped(MOUNTAIN, 2),
            ME.controls(DRAGON, 1),
        ]),
];

/// This module's scenarios by the card whose grant they show.
pub(super) static BY_CARD: &[(&str, &[Scenario])] = &[
    (ACOLYTE, ACOLYTES),
    (AGENT, AGENTS),
    (ARTISAN, ARTISANS),
    (OUTLANDER, OUTLANDERS),
    (ENTERTAINER, ENTERTAINERS),
    (SAILOR, SAILORS),
    (SOLDIERS, VETERANS),
];
