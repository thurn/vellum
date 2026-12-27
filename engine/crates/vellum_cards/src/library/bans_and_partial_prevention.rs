//! Damage prevented in part ([CR 615.10]), by a fixed amount or a count of creatures, all damage
//! prevented from sources of a chosen color ([CR 615.6]), a player kept from every ability but mana abilities and
//! loyalty abilities ([CR 602.5], [CR 606.2]), and counters of every kind kept from players and
//! from some permanents ([CR 122.1], [CR 122.6]).
//!
//! [CR 122.1]: https://yawgatog.com/resources/magic-rules/#R1221
//! [CR 122.6]: https://yawgatog.com/resources/magic-rules/#R1226
//! [CR 602.5]: https://yawgatog.com/resources/magic-rules/#R6025
//! [CR 606.2]: https://yawgatog.com/resources/magic-rules/#R6062
//! [CR 615.6]: https://yawgatog.com/resources/magic-rules/#R6156
//! [CR 615.10]: https://yawgatog.com/resources/magic-rules/#R61510

use vellum_card::{Colors, CounterKind};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use crate::{names, props};

const DJERU: &str = names::DJERU_WITH_EYES_OPEN;
const SPLENDOR: &str = names::OVERWHELMING_SPLENDOR;
const SOLEMNITY: &str = names::SOLEMNITY;
const AVATAR: &str = names::SHIELD_OF_THE_AVATAR;
const AVACYN: &str = names::AVACYN_GUARDIAN_ANGEL;

const WALKER: &str = props::PLANESWALKER.card;
const BEARS: &str = props::GREEN_CREATURE.card;
const SAMBAR: &str = props::VANILLA.card;
const GEIST: &str = props::FLIER.card;
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;
const SHOCK: &str = names::SHOCK;
const BOLT: &str = names::LIGHTNING_BOLT;
const TREASON: &str = names::ACT_OF_TREASON;
const STEAL: &str = names::STEAL_ARTIFACT;
const SKULLCRACK: &str = names::SKULLCRACK;
const TWIN_GODS: &str = names::DICTATE_OF_THE_TWIN_GODS;
const SORCERER: &str = names::PRODIGAL_SORCERER;
const WISPS: &str = names::CRIMSON_WISPS;
const BLUE_WISPS: &str = names::CERULEAN_WISPS;
const FANATIC: &str = names::MOGG_FANATIC;
const RIFT: &str = names::FLAME_RIFT;
const BEAST: &str = names::QUESTING_BEAST;
const STONE: &str = names::MIND_STONE;
const INFECTED: &str = names::GLISTENER_ELF;
const BALLISTA: &str = names::WALKING_BALLISTA;
const SAGA: &str = names::THE_ELDEST_REBORN;
const SPARK: &str = names::THE_AETHERSPARK;
const DRUID: &str = names::DEVOTED_DRUID;
const SNAKE: &str = names::SNAKE_OF_THE_GOLDEN_GROVE;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const SWAMP: &str = names::SWAMP;
const PLAINS: &str = names::PLAINS;

/// "If a source would deal damage to a planeswalker you control, prevent 1 of that damage."
const ONE_LESS: &[Scenario] = &[
    Scenario::new("A spell deals 1 less damage to your planeswalker")
        .interaction(&[SHOCK])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[DJERU, WALKER])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[SHOCK])
        .actions(&[
            THEM.casts(SHOCK),
            THEM.targets(WALKER),
            Resolve,
            ME.has_loyalty(WALKER, 2),
        ]),
    Scenario::new("Damage to you and to an opponent's planeswalker is not prevented")
        .interaction(&[SHOCK])
        .battlefield(P0, &[DJERU, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[WALKER])
        .hand(P0, &[SHOCK, SHOCK])
        .actions(&[
            ME.casts(SHOCK),
            ME.targets(WALKER),
            Resolve,
            THEM.has_loyalty(WALKER, 1),
            ME.casts(SHOCK),
            ME.targets_player(ME),
            Resolve,
            ME.life(18),
        ]),
    Scenario::new("Combat damage that can't be prevented is dealt in full")
        .interaction(&[BEAST])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[DJERU])
        .permanents(
            P0,
            &[Permanent::new(WALKER).counters(CounterKind::Loyalty, 6)],
        )
        .battlefield(P1, &[BEAST])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(BEAST),
            THEM.chooses(DecisionKind::AttackTarget, WALKER),
            ME.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(2, TurnStep::PostcombatMain),
            ME.has_loyalty(WALKER, 2),
        ]),
];

/// "Enchanted player can't activate abilities that aren't mana abilities or loyalty abilities."
const MANA_AND_LOYALTY: &[Scenario] = &[
    Scenario::new("The enchanted player activates mana abilities and loyalty abilities alone")
        .interaction(&[STONE])
        .battlefield(P0, &[PLAINS; 8])
        .battlefield(P1, &[STONE, SAMBAR, WALKER, FOREST])
        .hand(P0, &[SPLENDOR])
        .hand(P1, &[BEARS])
        .library(P1, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(SPLENDOR),
            ME.targets_player(THEM),
            Resolve,
            THEM.pt(SAMBAR, 1, 1),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.can_activate(STONE, false),
            THEM.can_activate(WALKER, true),
            // Mind Stone's mana ability helps to pay.
            THEM.casts(BEARS),
            THEM.tapped(STONE, 1),
            Resolve,
            THEM.pt(BEARS, 1, 1),
        ]),
    Scenario::new("The other player's abilities and creatures are as they were")
        .interaction(&[STONE])
        .battlefield(
            P0,
            &[
                PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, STONE,
                BEARS,
            ],
        )
        .hand(P0, &[SPLENDOR])
        .actions(&[
            ME.casts(SPLENDOR),
            ME.targets_player(THEM),
            Resolve,
            ME.pt(BEARS, 2, 2),
            ME.can_activate(STONE, true),
        ]),
];

/// "Players can't get counters. Counters can't be put on artifacts, creatures, enchantments, or
/// lands."
const NO_COUNTERS: &[Scenario] = &[
    Scenario::new("Damage from a source with infect gives no counter and costs no life")
        .interaction(&[INFECTED])
        .battlefield(P0, &[SOLEMNITY, INFECTED])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(INFECTED),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.player_counters(CounterKind::Poison, 0),
            THEM.life(20),
        ]),
    Scenario::new("A creature enters without its counters")
        .interaction(&[BALLISTA])
        .battlefield(P0, &[SOLEMNITY, FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[BALLISTA])
        .actions(&[
            ME.casts(BALLISTA),
            ME.x(2),
            Resolve,
            ME.has(Zone::Graveyard, BALLISTA, 1),
        ]),
    Scenario::new("A planeswalker enters with its loyalty and adds to it")
        .battlefield(P0, &[SOLEMNITY, ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[WALKER])
        .actions(&[
            ME.casts(WALKER),
            Resolve,
            ME.has_loyalty(WALKER, 3),
            ME.activates(WALKER, 0),
            ME.targets_player(THEM),
            ME.has_loyalty(WALKER, 5),
        ]),
    Scenario::new("A Saga never gets a lore counter")
        .interaction(&[SAGA])
        .battlefield(P0, &[SOLEMNITY, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[SAMBAR])
        .hand(P0, &[SAGA])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(SAGA),
            Resolve,
            ME.counters(SAGA, CounterKind::Lore, 0),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.answers(DecisionKind::Attacker, Pick::Done),
            advance_to(3, TurnStep::PrecombatMain),
            ME.counters(SAGA, CounterKind::Lore, 0),
            THEM.controls(SAMBAR, 1),
        ]),
    // The planeswalker has its loyalty before Solemnity, which removes none.
    Scenario::new("An artifact planeswalker can't pay to add loyalty")
        .interaction(&[SPARK])
        .battlefield(P0, &[SAMBAR, PLAINS, PLAINS, PLAINS, FOREST, FOREST])
        .permanents(
            P0,
            &[Permanent::new(SPARK).counters(CounterKind::Loyalty, 4)],
        )
        .hand(P0, &[SOLEMNITY, BEARS])
        .actions(&[
            ME.can_activate(SPARK, true),
            ME.casts(SOLEMNITY),
            Resolve,
            ME.has_loyalty(SPARK, 4),
            ME.can_activate(SPARK, false),
        ]),
    Scenario::new("An ability that costs a counter can't be activated")
        .interaction(&[DRUID])
        .battlefield(P0, &[SOLEMNITY, FOREST, FOREST])
        .permanents(P0, &[Permanent::new(DRUID).tapped()])
        .hand(P0, &[BEARS])
        .actions(&[ME.can_activate(DRUID, false)]),
    Scenario::new("An opponent can't pay tribute")
        .interaction(&[SNAKE])
        .battlefield(P0, &[SOLEMNITY, FOREST, FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[SNAKE])
        .actions(&[
            ME.casts(SNAKE),
            Resolve,
            Resolve,
            ME.pt(SNAKE, 4, 4),
            ME.life(24),
        ]),
];

/// You control Shield of the Avatar and the rest of `mine`, with the mana to equip once, and the opponent has
/// `spells` and Mountains and an Island to cast them. The last of `spells` stays in hand, so that
/// the game stops while the one before it is on the stack.
const fn avatar(
    name: &'static str,
    mine: &'static [&'static str],
    spells: &'static [&'static str],
) -> Scenario {
    Scenario::new(name)
        .battlefield(P0, mine)
        .battlefield(
            P1,
            &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, ISLAND],
        )
        .hand(P1, spells)
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND, ISLAND])
}

const BEARS_AND_ELK: &[&str] = &[AVATAR, BEARS, SAMBAR, PLAINS, PLAINS];

/// "If a source would deal damage to equipped creature, prevent X of that damage, where X is the
/// number of creatures you control."
const COUNTED: &[Scenario] = &[
    // The equipped creature counts itself. 3 damage is 1, and then 1 more, which is lethal.
    avatar(
        "Each damage to the equipped creature is less by the creatures you control",
        BEARS_AND_ELK,
        &[BOLT, BOLT, BOLT],
    )
    .interaction(&[BOLT])
    .actions(&[
        ME.activates(AVATAR, 1),
        ME.targets(BEARS),
        Resolve,
        ME.passes(),
        THEM.casts(BOLT),
        THEM.targets(BEARS),
        Resolve,
        ME.controls(BEARS, 1),
        ME.passes(),
        THEM.casts(BOLT),
        THEM.targets(BEARS),
        Resolve,
        ME.has(Zone::Graveyard, BEARS, 1),
    ]),
    // "Use the number of creatures you control when damage would be dealt."
    avatar(
        "The creatures are counted as the damage would be dealt",
        BEARS_AND_ELK,
        &[SHOCK, BOLT, SHOCK],
    )
    .interaction(&[SHOCK, BOLT])
    .actions(&[
        ME.activates(AVATAR, 1),
        ME.targets(BEARS),
        Resolve,
        ME.passes(),
        THEM.casts(SHOCK),
        THEM.targets(SAMBAR),
        Resolve,
        ME.has(Zone::Graveyard, SAMBAR, 1),
        ME.passes(),
        THEM.casts(BOLT),
        THEM.targets(BEARS),
        Resolve,
        ME.has(Zone::Graveyard, BEARS, 1),
    ]),
    // Prevented of the 4 damage as a whole, 2 would be left.
    avatar(
        "Damage from two blockers is prevented for each of them",
        BEARS_AND_ELK,
        &[],
    )
    .permanents(P1, &[Permanent::new(BEARS), Permanent::new(SAMBAR)])
    .actions(&[
        ME.activates(AVATAR, 1),
        ME.targets(BEARS),
        Resolve,
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(BEARS),
        ME.done_attacking(),
        THEM.chooses(DecisionKind::Blocker, BEARS),
        THEM.chooses(DecisionKind::Blocker, SAMBAR),
        ME.chooses(DecisionKind::DamageDivision, SAMBAR),
        advance_to(1, TurnStep::PostcombatMain),
        ME.controls(BEARS, 1),
    ]),
    avatar(
        "Damage to you and your other creatures is dealt",
        BEARS_AND_ELK,
        &[SHOCK, SHOCK, SHOCK],
    )
    .interaction(&[SHOCK])
    .actions(&[
        ME.activates(AVATAR, 1),
        ME.targets(BEARS),
        Resolve,
        ME.passes(),
        THEM.casts(SHOCK),
        THEM.targets_player(ME),
        Resolve,
        ME.life(18),
        ME.passes(),
        THEM.casts(SHOCK),
        THEM.targets(SAMBAR),
        Resolve,
        ME.has(Zone::Graveyard, SAMBAR, 1),
    ]),
    // The Equipment's controller still has two creatures, and the thief only the Bears.
    avatar(
        "The Equipment's controller is who counts, on a creature another player took",
        &[AVATAR, BEARS, SAMBAR, GEIST, PLAINS, PLAINS],
        &[TREASON, BOLT, BOLT],
    )
    .interaction(&[TREASON, BOLT])
    .actions(&[
        ME.activates(AVATAR, 1),
        ME.targets(BEARS),
        Resolve,
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        THEM.passes(),
        ME.done_attacking(),
        advance_to(2, TurnStep::PrecombatMain),
        THEM.casts(TREASON),
        THEM.targets(BEARS),
        Resolve,
        THEM.controls(BEARS, 1),
        THEM.casts(BOLT),
        THEM.targets(BEARS),
        Resolve,
        THEM.controls(BEARS, 1),
    ]),
    // It stays attached, and its new controller has no creature.
    avatar(
        "A stolen Shield counts the creatures of the player who took it",
        BEARS_AND_ELK,
        &[STEAL, SHOCK, SHOCK],
    )
    .interaction(&[STEAL, SHOCK])
    .battlefield(
        P1,
        &[MOUNTAIN, MOUNTAIN, MOUNTAIN, ISLAND, ISLAND, ISLAND, ISLAND],
    )
    .actions(&[
        ME.activates(AVATAR, 1),
        ME.targets(BEARS),
        Resolve,
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        THEM.passes(),
        ME.done_attacking(),
        advance_to(2, TurnStep::PrecombatMain),
        THEM.casts(STEAL),
        Resolve,
        THEM.controls(AVATAR, 1),
        THEM.casts(SHOCK),
        THEM.targets(BEARS),
        Resolve,
        ME.has(Zone::Graveyard, BEARS, 1),
    ]),
    avatar(
        "Damage that can't be prevented is dealt in full to the equipped creature",
        &[
            AVATAR, BEARS, SAMBAR, PLAINS, PLAINS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
        ],
        &[],
    )
    .interaction(&[SKULLCRACK, SHOCK])
    .hand(P0, &[SKULLCRACK, SHOCK, SHOCK])
    .actions(&[
        ME.activates(AVATAR, 1),
        ME.targets(BEARS),
        Resolve,
        ME.casts(SKULLCRACK),
        ME.targets_player(THEM),
        Resolve,
        ME.casts(SHOCK),
        ME.targets(BEARS),
        Resolve,
        ME.has(Zone::Graveyard, BEARS, 1),
    ]),
    // 3 damage is 1, and then 2.
    avatar(
        "The creature's controller may prevent before the damage is doubled",
        &[AVATAR, WOLF, SAMBAR, TWIN_GODS, PLAINS, PLAINS],
        &[BOLT, BOLT],
    )
    .interaction(&[TWIN_GODS, BOLT])
    .actions(&[
        ME.activates(AVATAR, 1),
        ME.targets(WOLF),
        Resolve,
        ME.passes(),
        THEM.casts(BOLT),
        THEM.targets(WOLF),
        Resolve,
        ME.picks(AVATAR),
        ME.controls(WOLF, 1),
    ]),
    // 3 damage is 6, and then 4.
    avatar(
        "The creature's controller may prevent after the damage is doubled",
        &[AVATAR, WOLF, SAMBAR, TWIN_GODS, PLAINS, PLAINS],
        &[BOLT, BOLT],
    )
    .interaction(&[TWIN_GODS, BOLT])
    .actions(&[
        ME.activates(AVATAR, 1),
        ME.targets(WOLF),
        Resolve,
        ME.passes(),
        THEM.casts(BOLT),
        THEM.targets(WOLF),
        Resolve,
        ME.picks(TWIN_GODS),
        ME.has(Zone::Graveyard, WOLF, 1),
    ]),
];

/// You control Avacyn, a Wetland Sambar, a planeswalker and nine Plains, and the opponent has
/// Prodigal Sorcerer, `spells` and Mountains to cast them.
const fn avacyn(name: &'static str, spells: &'static [&'static str]) -> Scenario {
    Scenario::new(name)
        .battlefield(
            P0,
            &[
                AVACYN, SAMBAR, WALKER, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS,
                PLAINS, PLAINS,
            ],
        )
        .battlefield(P1, &[SORCERER, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P1, spells)
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND, ISLAND])
}

/// "Prevent all damage that would be dealt to [the target] this turn by sources of the color of
/// your choice."
const OF_A_COLOR: &[Scenario] = &[
    avacyn(
        "All damage of the chosen color to the creature is prevented, and no other",
        &[SHOCK, SHOCK],
    )
    .interaction(&[SHOCK, SORCERER])
    .actions(&[
        ME.activates(AVACYN, 0),
        ME.targets(SAMBAR),
        Resolve,
        ME.chooses_color(Colors::RED),
        ME.passes(),
        THEM.casts(SHOCK),
        THEM.targets(SAMBAR),
        Resolve,
        ME.controls(SAMBAR, 1),
        ME.passes(),
        THEM.casts(SHOCK),
        THEM.targets(SAMBAR),
        Resolve,
        ME.controls(SAMBAR, 1),
        ME.passes(),
        THEM.activates(SORCERER, 0),
        THEM.targets(SAMBAR),
        Resolve,
        ME.has(Zone::Graveyard, SAMBAR, 1),
    ]),
    avacyn("A second color leaves the first shield its own", &[SHOCK])
        .interaction(&[SHOCK, SORCERER])
        .actions(&[
            ME.activates(AVACYN, 0),
            ME.targets(SAMBAR),
            Resolve,
            ME.chooses_color(Colors::RED),
            ME.activates(AVACYN, 0),
            ME.targets(SAMBAR),
            Resolve,
            ME.chooses_color(Colors::BLUE),
            ME.passes(),
            THEM.casts(SHOCK),
            THEM.targets(SAMBAR),
            Resolve,
            ME.controls(SAMBAR, 1),
            ME.passes(),
            THEM.activates(SORCERER, 0),
            THEM.targets(SAMBAR),
            Resolve,
            ME.controls(SAMBAR, 1),
        ]),
    // "The color of a source ... is checked only when it would deal that damage."
    avacyn(
        "A source that became the chosen color later is prevented",
        &[],
    )
    .interaction(&[WISPS, SORCERER])
    .battlefield(
        P0,
        &[
            AVACYN, SAMBAR, SORCERER, PLAINS, PLAINS, PLAINS, PLAINS, MOUNTAIN,
        ],
    )
    .hand(P0, &[WISPS])
    .actions(&[
        ME.activates(AVACYN, 0),
        ME.targets(SAMBAR),
        Resolve,
        ME.chooses_color(Colors::RED),
        ME.casts(WISPS),
        ME.targets(SORCERER),
        Resolve,
        ME.activates(SORCERER, 0),
        ME.targets(SAMBAR),
        Resolve,
        ME.tapped(SORCERER, 1),
        ME.controls(SAMBAR, 1),
    ]),
    // CR 608.2h: a source that has left is read as it last existed on the battlefield. The card in
    // the graveyard is red.
    avacyn(
        "A source sacrificed to deal its damage is the color it was",
        &[],
    )
    .interaction(&[FANATIC, BLUE_WISPS, SORCERER])
    .battlefield(
        P0,
        &[
            AVACYN, SAMBAR, FANATIC, PLAINS, PLAINS, PLAINS, PLAINS, ISLAND,
        ],
    )
    .hand(P0, &[BLUE_WISPS])
    .actions(&[
        ME.activates(AVACYN, 0),
        ME.targets(SAMBAR),
        Resolve,
        ME.chooses_color(Colors::BLUE),
        ME.casts(BLUE_WISPS),
        ME.targets(FANATIC),
        Resolve,
        ME.activates(FANATIC, 0),
        ME.targets(SAMBAR),
        Resolve,
        ME.has(Zone::Graveyard, FANATIC, 1),
        ME.controls(SAMBAR, 1),
    ]),
    avacyn(
        "A shield on you leaves your planeswalkers and creatures alone",
        &[SHOCK, SHOCK, SHOCK],
    )
    .interaction(&[SHOCK, SORCERER])
    .actions(&[
        ME.activates(AVACYN, 1),
        ME.targets_player(ME),
        Resolve,
        ME.chooses_color(Colors::RED),
        ME.passes(),
        THEM.casts(SHOCK),
        THEM.targets_player(ME),
        Resolve,
        ME.life(20),
        ME.passes(),
        THEM.casts(SHOCK),
        THEM.targets(WALKER),
        Resolve,
        ME.has_loyalty(WALKER, 1),
        ME.passes(),
        THEM.casts(SHOCK),
        THEM.targets(SAMBAR),
        Resolve,
        ME.has(Zone::Graveyard, SAMBAR, 1),
    ]),
    avacyn(
        "A shield on a planeswalker leaves its controller alone",
        &[SHOCK, SHOCK],
    )
    .interaction(&[SHOCK, SORCERER])
    .actions(&[
        ME.activates(AVACYN, 1),
        ME.targets(WALKER),
        Resolve,
        ME.chooses_color(Colors::RED),
        ME.passes(),
        THEM.casts(SHOCK),
        THEM.targets(WALKER),
        Resolve,
        ME.has_loyalty(WALKER, 3),
        ME.passes(),
        THEM.casts(SHOCK),
        THEM.targets_player(ME),
        Resolve,
        ME.life(18),
    ]),
    avacyn(
        "Damage that can't be prevented passes a shield against its color",
        &[],
    )
    .interaction(&[SKULLCRACK, SHOCK, SORCERER])
    .battlefield(
        P0,
        &[
            AVACYN, SAMBAR, PLAINS, PLAINS, PLAINS, PLAINS, MOUNTAIN, MOUNTAIN, MOUNTAIN,
        ],
    )
    .hand(P0, &[SKULLCRACK, SHOCK])
    .actions(&[
        ME.activates(AVACYN, 0),
        ME.targets(SAMBAR),
        Resolve,
        ME.chooses_color(Colors::RED),
        ME.casts(SKULLCRACK),
        ME.targets_player(THEM),
        Resolve,
        ME.casts(SHOCK),
        ME.targets(SAMBAR),
        Resolve,
        ME.has(Zone::Graveyard, SAMBAR, 1),
    ]),
    avacyn("The shield against a color ends with the turn", &[SHOCK])
        .interaction(&[SHOCK, SORCERER])
        .actions(&[
            ME.activates(AVACYN, 0),
            ME.targets(SAMBAR),
            Resolve,
            ME.chooses_color(Colors::RED),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(SHOCK),
            THEM.targets(SAMBAR),
            Resolve,
            ME.has(Zone::Graveyard, SAMBAR, 1),
        ]),
    Scenario::new("Avacyn's first ability needs another creature")
        .interaction(&[SHOCK])
        .battlefield(P0, &[AVACYN, PLAINS, PLAINS, MOUNTAIN])
        .hand(P0, &[SHOCK])
        .actions(&[ME.can_activate(AVACYN, false)]),
    // The shield is on the player targeted and on no one else at the table.
    Scenario::new("A shield on another of three players protects that player alone")
        .interaction(&[RIFT])
        .seats(3)
        .battlefield(
            P0,
            &[
                AVACYN, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, MOUNTAIN, MOUNTAIN,
            ],
        )
        .hand(P0, &[RIFT])
        .actions(&[
            ME.activates(AVACYN, 1),
            ME.targets_player(Player(P2)),
            Resolve,
            ME.chooses_color(Colors::RED),
            ME.casts(RIFT),
            Resolve,
            Player(P2).life(20),
            Player(P1).life(16),
            ME.life(16),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (DJERU, ONE_LESS),
    (AVATAR, COUNTED),
    (AVACYN, OF_A_COLOR),
    (SPLENDOR, MANA_AND_LOYALTY),
    (SOLEMNITY, NO_COUNTERS),
];
