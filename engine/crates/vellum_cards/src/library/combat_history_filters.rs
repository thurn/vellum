//! What a trigger reads of the creature that died ([CR 608.2h]): "the effect uses the object's
//! last known information." Beside it, targets that leave out commanders or Dragons, a damage
//! spell that asks where it was cast from, and a check of departures across the whole table.
//!
//! [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h

use vellum_card::{Castings, FaceIx};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, GameFormat, P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use crate::{names, props};

const PROWLER: &str = names::GUILDSWORN_PROWLER;
const LOZHAN: &str = names::LOZHAN_DRAGONS_LEGACY;
const DRAGON: &str = names::WRATHFUL_RED_DRAGON;
const WASITORA: &str = names::WASITORA_NEKORU_QUEEN;
const SAREVOK: &str = names::SAREVOK_DEATHBRINGER;
const FIREBALL: &str = names::DELAYED_BLAST_FIREBALL;
const CRYSTAL: &str = names::CRYSTAL_DRAGON;
const URBORG: &str = names::URBORG_TOMB_OF_YAWGMOTH;
const ARCANIS: &str = names::ARCANIS_THE_OMNIPOTENT;
const RAY: &str = names::RAY_OF_COMMAND;
const BOLT: &str = names::LIGHTNING_BOLT;
const DISSENTER: &str = names::DOOMED_DISSENTER;
const CANNONADE: &str = names::FIERY_CANNONADE;
const CAT: &str = "Cat Dragon Token";
const BEARS: &str = props::GREEN_CREATURE.card;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const THIRD: Player = Player(P2);

/// "If it wasn't blocking" is asked of the creature as it last was on the battlefield.
const DIED_BLOCKING: &[Scenario] = &[
    Scenario::new("Guildsworn Prowler that dies blocking draws nothing")
        .battlefield(P0, &[BEARS])
        .battlefield(P1, &[PROWLER])
        .library(P1, &[PLAINS; 3])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            THEM.chooses(DecisionKind::Blocker, PROWLER),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.has(Zone::Graveyard, PROWLER, 1),
            THEM.has_cards(Zone::Hand, 0),
        ]),
    Scenario::new("Guildsworn Prowler that dies outside combat draws a card")
        .interaction(&[BOLT])
        .battlefield(P0, &[MOUNTAIN])
        .hand(P0, &[BOLT])
        .battlefield(P1, &[PROWLER])
        .library(P1, &[PLAINS; 3])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(PROWLER),
            Resolve,
            Resolve,
            THEM.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("A stolen Prowler removed from blocking draws for its new controller")
        .interaction(&[RAY, BOLT])
        .battlefield(P0, &[BEARS, ISLAND, ISLAND, ISLAND, ISLAND, MOUNTAIN])
        .hand(P0, &[RAY, BOLT])
        .battlefield(P1, &[PROWLER])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.passes(),
            THEM.chooses(DecisionKind::Blocker, PROWLER),
            ME.casts(RAY),
            Resolve,
            ME.casts(BOLT),
            ME.targets(PROWLER),
            Resolve,
            Resolve,
            ME.has_cards(Zone::Hand, 1),
            THEM.has_cards(Zone::Hand, 0),
        ]),
];

/// Two identical creatures that die together need no ordering of their triggers, though only one
/// was blocking: a game with no card that asks records no difference between them.
const ALIKE_AS_THEY_DIE: &[Scenario] = &[Scenario::new(
    "Two Doomed Dissenters that die together are not ordered though only one was blocking",
)
.interaction(&[CANNONADE])
.battlefield(P0, &[BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN])
.hand(P0, &[CANNONADE])
.battlefield(P1, &[DISSENTER, DISSENTER])
.actions(&[
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(BEARS),
    ME.passes(),
    THEM.chooses(DecisionKind::Blocker, DISSENTER),
    THEM.answers(DecisionKind::Blocker, Pick::Done),
    ME.casts(CANNONADE),
    Resolve,
    Resolve,
    Resolve,
    THEM.controls("Zombie Token", 2),
])];

/// An Adventure spell's mana value is its own, and "any target that isn't a commander" leaves
/// out each player's commander while keeping both players. The Adventure returns a legendary land.
const NOT_A_COMMANDER: &[Scenario] =
    &[
        Scenario::new(
            "Lozhan can't target a commander when Rob the Hoard returns a legendary land",
        )
        .interaction(&[CRYSTAL, URBORG, ARCANIS])
        .format(GameFormat::Commander)
        .command_zone(P0, &[])
        .command_zone(P1, &[])
        .commander(P0, LOZHAN)
        .commander(P1, ARCANIS)
        .battlefield(P0, &[LOZHAN, PLAINS, PLAINS])
        .battlefield(P1, &[ARCANIS, BEARS])
        .hand(P0, &[CRYSTAL])
        .graveyard(P0, &[URBORG])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .actions(&[
            ME.casts_face(CRYSTAL, FaceIx::BACK),
            ME.deciding(DecisionKind::Target, 3),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(38),
            Resolve,
            ME.has(Zone::Hand, URBORG, 1),
        ]),
    ];

/// "Any target that isn't a Dragon": players and other creatures.
const NOT_A_DRAGON: &[Scenario] =
    &[
        Scenario::new("A damaged Dragon deals that much to a target that isn't a Dragon")
            .interaction(&[BOLT])
            .battlefield(P0, &[DRAGON, MOUNTAIN])
            .hand(P0, &[BOLT])
            .battlefield(P1, &[BEARS])
            .actions(&[
                ME.casts(BOLT),
                ME.targets(DRAGON),
                Resolve,
                ME.deciding(DecisionKind::Target, 3),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
            ]),
    ];

/// The token is made only when the damaged player has no creature to sacrifice.
const SACRIFICE_OR_TOKEN: &[Scenario] = &[
    Scenario::new("Wasitora's victim sacrifices a creature and no token is made")
        .battlefield(P0, &[WASITORA])
        .battlefield(P1, &[BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(WASITORA),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.has(Zone::Graveyard, BEARS, 1),
            ME.controls(CAT, 0),
        ]),
    Scenario::new("Wasitora makes a Cat Dragon when its victim has no creature")
        .battlefield(P0, &[WASITORA])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(WASITORA),
            advance_to(1, TurnStep::PostcombatMain),
            ME.controls(CAT, 1),
        ]),
];

/// "If no permanents left the battlefield this turn" is asked of the whole table, at each
/// player's end step.
const NOTHING_LEFT: &[Scenario] = &[
    Scenario::new("Sarevok drains each of three players at their own end step")
        .seats(3)
        .battlefield(P0, &[SAREVOK])
        .library(P0, &[PLAINS; 4])
        .library(P1, &[PLAINS; 4])
        .library(P2, &[PLAINS; 4])
        .actions(&[
            ME.done_attacking(),
            advance_to(4, TurnStep::Upkeep),
            ME.life(17),
            THEM.life(17),
            THIRD.life(17),
        ]),
    Scenario::new("Sarevok drains nobody in a turn an opponent's creature died")
        .interaction(&[BOLT])
        .battlefield(P0, &[SAREVOK, MOUNTAIN])
        .hand(P0, &[BOLT])
        .battlefield(P1, &[BEARS])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::Upkeep),
            ME.life(20),
            THEM.life(20),
        ]),
    // CR 800.4i: "the effect can find actions that were taken by a player who has left the
    // game."
    Scenario::new("Sarevok drains nobody after a player whose creature died has left")
        .interaction(&[BOLT])
        .seats(3)
        .life(P2, 3)
        .battlefield(P0, &[SAREVOK, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[BOLT, BOLT])
        .battlefield(P2, &[BEARS])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            THIRD.has(Zone::Graveyard, BEARS, 1),
            ME.casts(BOLT),
            ME.targets_player(THIRD),
            Resolve,
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::Upkeep),
            ME.life(20),
            THEM.life(20),
        ]),
    // CR 800.4a: the permanents of a player who leaves leave the battlefield with them.
    Scenario::new("Sarevok drains nobody in a turn a player left with their creature")
        .interaction(&[BOLT])
        .seats(3)
        .life(P2, 3)
        .battlefield(P0, &[SAREVOK, MOUNTAIN])
        .hand(P0, &[BOLT])
        .battlefield(P2, &[BEARS])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THIRD),
            Resolve,
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::Upkeep),
            ME.life(20),
            THEM.life(20),
        ]),
];

/// The damage is 2 from the hand and 5 from exile, to each opponent and their creatures alone.
const BLAST: &[Scenario] = &[
    Scenario::new("Delayed Blast Fireball hits each of two opponents and their creatures")
        .seats(3)
        .battlefield(P0, &[BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[FIREBALL])
        .battlefield(P1, &[BEARS])
        .battlefield(P2, &[BEARS])
        .actions(&[
            ME.casts(FIREBALL),
            Resolve,
            ME.life(20),
            THEM.life(18),
            THIRD.life(18),
            ME.controls(BEARS, 1),
            THEM.has(Zone::Graveyard, BEARS, 1),
            THIRD.has(Zone::Graveyard, BEARS, 1),
        ]),
    Scenario::new("A foretold Delayed Blast Fireball deals 5 from exile")
        .battlefield(
            P0,
            &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .hand(P0, &[FIREBALL])
        .library(P0, &[ISLAND; 4])
        .library(P1, &[ISLAND; 4])
        .actions(&[
            ME.activates(FIREBALL, 1),
            ME.has(Zone::Exile, FIREBALL, 1),
            advance_to(3, TurnStep::PrecombatMain),
            Action::Cast {
                player: P0,
                card: FIREBALL,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            Resolve,
            THEM.life(15),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (PROWLER, DIED_BLOCKING),
    (LOZHAN, NOT_A_COMMANDER),
    (DRAGON, NOT_A_DRAGON),
    (WASITORA, SACRIFICE_OR_TOKEN),
    (SAREVOK, NOTHING_LEFT),
    (FIREBALL, BLAST),
    (DISSENTER, ALIKE_AS_THEY_DIE),
];
