//! Triggers on what an event did to several things or made happen: a permanent entering that
//! causes an ability to trigger, any creature blocking, several cards discarded together, and an
//! attack on planeswalkers.

use vellum_card::{CounterKind, FaceIx};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, GameFormat, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const PROCTOR: &str = names::STRICT_PROCTOR;
const SPAWN: &str = names::ABOLETH_SPAWN;
const KAVU: &str = names::FLAMETONGUE_KAVU;
const NORN: &str = names::ELESH_NORN_GRAND_CENOBITE;
const ONSLAUGHT: &str = names::MAGE_HUNTERS_ONSLAUGHT;
const THEORIST: &str = names::CONSPIRACY_THEORIST;
const MILA: &str = names::MILA_CRAFTY_COMPANION;

/// The back face of [`MILA`].
const LUKKA: &str = "Lukka, Wayward Bonder";

const VISIONARY: &str = names::ELVISH_VISIONARY;
const SCAVENGER: &str = names::DREADWING_SCAVENGER;
const WARMASTER: &str = names::ELVISH_WARMASTER;
const LYNX: &str = names::STEPPE_LYNX;
const LOOTING: &str = names::FAITHLESS_LOOTING;
const BOLT: &str = names::LIGHTNING_BOLT;
const BEARS: &str = props::GREEN_CREATURE.card;
const SAMBAR: &str = props::VANILLA.card;
const JACE: &str = props::PLANESWALKER.card;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;

/// "Whenever a permanent entering causes a triggered ability to trigger, counter that ability
/// unless its controller pays {2}."
const ENTRIES: &[Scenario] = &[
    Scenario::new("Paying {2} keeps the ability a creature's entering triggered")
        .interaction(&[VISIONARY])
        .battlefield(P0, &[PROCTOR, FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[VISIONARY])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(VISIONARY),
            Resolve,
            stack(2),
            Resolve,
            ME.yes(),
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
            ME.tapped(FOREST, 4),
        ]),
    Scenario::new("The ability is countered when its controller declines to pay")
        .interaction(&[VISIONARY])
        .battlefield(P0, &[PROCTOR, FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[VISIONARY])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(VISIONARY),
            Resolve,
            stack(2),
            Resolve,
            ME.no(),
            stack(0),
            ME.has_cards(Zone::Hand, 0),
            ME.controls(VISIONARY, 1),
            ME.tapped(FOREST, 2),
        ]),
    Scenario::new("An opponent's ability is countered on their own turn when they can't pay")
        .interaction(&[VISIONARY])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[PROCTOR])
        .battlefield(P1, &[FOREST, FOREST])
        .hand(P1, &[VISIONARY])
        .library(P1, &[ISLAND, ISLAND])
        .actions(&[
            THEM.casts(VISIONARY),
            Resolve,
            stack(2),
            Resolve,
            stack(0),
            THEM.has_cards(Zone::Hand, 0),
            THEM.controls(VISIONARY, 1),
        ]),
    Scenario::new("Two Proctors each ask for {2}")
        .interaction(&[VISIONARY])
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST, FOREST])
        .battlefield(P1, &[PROCTOR, PROCTOR])
        .hand(P0, &[VISIONARY])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(VISIONARY),
            Resolve,
            stack(3),
            Resolve,
            ME.yes(),
            stack(2),
            Resolve,
            ME.yes(),
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("The ability of another permanent is countered when a land enters")
        .interaction(&[LYNX])
        .battlefield(P0, &[LYNX])
        .battlefield(P1, &[PROCTOR])
        .hand(P0, &[PLAINS])
        .actions(&[
            ME.plays(PLAINS),
            stack(2),
            Resolve,
            stack(0),
            ME.pt(LYNX, 0, 1),
        ]),
    Scenario::new("An ability on one or more creatures entering is countered too")
        .interaction(&[WARMASTER, names::LLANOWAR_ELVES])
        .battlefield(P0, &[WARMASTER, FOREST])
        .battlefield(P1, &[PROCTOR])
        .hand(P0, &[names::LLANOWAR_ELVES])
        .actions(&[
            ME.casts(names::LLANOWAR_ELVES),
            Resolve,
            stack(2),
            Resolve,
            stack(0),
            ME.controls("Elf Warrior Token", 0),
        ]),
    Scenario::new("Of an ability on entering or attacking, only the entry is taxed")
        .interaction(&[SCAVENGER])
        .battlefield(P0, &[SCAVENGER])
        .battlefield(P1, &[PROCTOR])
        .hand(P0, &[SWAMP])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SCAVENGER),
            ME.picks(SWAMP),
            ME.has(Zone::Hand, ISLAND, 1),
        ]),
    Scenario::new("The entry of a creature that also triggers on attacking is taxed")
        .interaction(&[SCAVENGER])
        .battlefield(P0, &[ISLAND, SWAMP, SWAMP])
        .battlefield(P1, &[PROCTOR])
        .hand(P0, &[SCAVENGER])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(SCAVENGER),
            Resolve,
            stack(2),
            Resolve,
            stack(0),
            ME.has_cards(Zone::Graveyard, 0),
        ]),
    Scenario::new("An ability removed for want of a target leaves the next one taxed once")
        .interaction(&[names::UKTABI_ORANGUTAN, names::SOUL_WARDEN])
        .battlefield(
            P0,
            &[names::SOUL_WARDEN, FOREST, FOREST, FOREST, FOREST, FOREST],
        )
        .battlefield(P1, &[PROCTOR])
        .hand(P0, &[names::UKTABI_ORANGUTAN])
        .actions(&[
            ME.casts(names::UKTABI_ORANGUTAN),
            Resolve,
            ME.chooses(DecisionKind::TriggerOrder, names::UKTABI_ORANGUTAN),
            THEM.chooses(DecisionKind::TriggerOrder, PROCTOR),
            stack(3),
            Resolve,
            ME.yes(),
            Resolve,
            Resolve,
            ME.life(21),
        ]),
    // Strict Proctor is 0/2 until Elesh Norn enters and gives it -2/-2.
    Scenario::new("A Proctor that dies before the ability is on the stack still taxes it")
        .interaction(&[NORN, names::SOUL_WARDEN])
        .battlefield(
            P0,
            &[
                names::SOUL_WARDEN,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
            ],
        )
        .permanents(
            P1,
            &[Permanent::new(PROCTOR).counters(CounterKind::MinusOne, 1)],
        )
        .hand(P0, &[NORN])
        .actions(&[
            ME.casts(NORN),
            Resolve,
            THEM.controls(PROCTOR, 0),
            stack(2),
            Resolve,
            stack(0),
            ME.life(20),
        ]),
    Scenario::new("A creature with no triggered ability enters untaxed")
        .battlefield(P0, &[PROCTOR, FOREST, FOREST])
        .hand(P0, &[BEARS])
        .actions(&[ME.casts(BEARS), Resolve, stack(0), ME.controls(BEARS, 1)]),
];

/// "Whenever a creature entering under an opponent's control causes a triggered ability of that
/// creature to trigger, you may copy that ability. You may choose new targets for the copy."
/// The Spawn is the other player's, so that the player whose turn it is casts the creature.
const OWN_ENTRIES: &[Scenario] = &[
    Scenario::new("The copy of an entering creature's ability resolves before the original")
        .interaction(&[VISIONARY])
        .battlefield(P0, &[FOREST, FOREST])
        .battlefield(P1, &[SPAWN])
        .hand(P0, &[VISIONARY])
        .library(P0, &[ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(VISIONARY),
            Resolve,
            stack(2),
            Resolve,
            THEM.yes(),
            stack(2),
            Resolve,
            THEM.has_cards(Zone::Hand, 1),
            ME.has_cards(Zone::Hand, 0),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("The player who declines the copy leaves the original alone")
        .interaction(&[VISIONARY])
        .battlefield(P0, &[FOREST, FOREST])
        .battlefield(P1, &[SPAWN])
        .hand(P0, &[VISIONARY])
        .library(P0, &[ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(VISIONARY),
            Resolve,
            Resolve,
            THEM.no(),
            stack(1),
            Resolve,
            THEM.has_cards(Zone::Hand, 0),
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("Two Spawns each copy the entering creature's ability")
        .interaction(&[VISIONARY])
        .battlefield(P0, &[FOREST, FOREST])
        .battlefield(P1, &[SPAWN, SPAWN])
        .hand(P0, &[VISIONARY])
        .library(P0, &[ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(VISIONARY),
            Resolve,
            stack(3),
            Resolve,
            THEM.yes(),
            Resolve,
            Resolve,
            THEM.yes(),
            Resolve,
            THEM.has_cards(Zone::Hand, 2),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("The copy of an entering creature's ability gets a target of its own")
        .interaction(&[KAVU])
        .battlefield(P0, &[SAMBAR, FOREST, FOREST, FOREST, MOUNTAIN])
        .battlefield(P1, &[SPAWN, BEARS])
        .hand(P0, &[KAVU])
        .actions(&[
            ME.casts(KAVU),
            Resolve,
            ME.targets(BEARS),
            stack(2),
            Resolve,
            THEM.yes(),
            THEM.targets(SAMBAR),
            Resolve,
            ME.has(Zone::Graveyard, SAMBAR, 1),
            THEM.controls(BEARS, 1),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
        ]),
    Scenario::new("An ability of another permanent that sees the creature enter is not copied")
        .interaction(&[names::SOUL_WARDEN])
        .battlefield(P0, &[names::SOUL_WARDEN, FOREST, FOREST])
        .battlefield(P1, &[SPAWN])
        .hand(P0, &[BEARS])
        .actions(&[
            ME.casts(BEARS),
            Resolve,
            stack(1),
            Resolve,
            ME.life(21),
            THEM.life(20),
        ]),
    Scenario::new("An entering permanent that is no creature has its ability left alone")
        .interaction(&[names::ICHOR_WELLSPRING])
        .battlefield(P0, &[FOREST, FOREST])
        .battlefield(P1, &[SPAWN])
        .hand(P0, &[names::ICHOR_WELLSPRING])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(names::ICHOR_WELLSPRING),
            Resolve,
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("A creature you control entering has its ability left alone")
        .interaction(&[VISIONARY])
        .battlefield(P0, &[SPAWN, FOREST, FOREST])
        .hand(P0, &[VISIONARY])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(VISIONARY),
            Resolve,
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
    // The Visionary is 0/-1 on the battlefield and dies before its ability is put on the stack.
    Scenario::new("The ability of a creature that died as it entered is copied")
        .interaction(&[VISIONARY, NORN])
        .battlefield(P0, &[FOREST, FOREST])
        .battlefield(P1, &[SPAWN, NORN])
        .hand(P0, &[VISIONARY])
        .library(P0, &[ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(VISIONARY),
            Resolve,
            ME.has(Zone::Graveyard, VISIONARY, 1),
            stack(2),
            Resolve,
            THEM.yes(),
            Resolve,
            THEM.has_cards(Zone::Hand, 1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("The ability of an entering creature is copied after it was countered")
        .interaction(&[VISIONARY, PROCTOR])
        .battlefield(P0, &[FOREST, FOREST])
        .battlefield(P1, &[SPAWN, PROCTOR])
        .hand(P0, &[VISIONARY])
        .library(P0, &[ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(VISIONARY),
            Resolve,
            THEM.chooses(DecisionKind::TriggerOrder, SPAWN),
            stack(3),
            Resolve,
            stack(1),
            Resolve,
            THEM.yes(),
            Resolve,
            THEM.has_cards(Zone::Hand, 1),
            ME.has_cards(Zone::Hand, 0),
        ]),
];

/// "Whenever a creature blocks this turn, its controller loses 1 life."
const BLOCKS: &[Scenario] = &[
    Scenario::new("Each creature that blocks costs its controller 1 life, until the turn ends")
        .battlefield(P0, &[SAMBAR, SWAMP, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[BEARS, SAMBAR, PROCTOR])
        .interaction(&[PROCTOR])
        .hand(P0, &[ONSLAUGHT])
        .actions(&[
            ME.casts(ONSLAUGHT),
            ME.targets(PROCTOR),
            Resolve,
            THEM.has(Zone::Graveyard, PROCTOR, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SAMBAR),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            THEM.chooses(DecisionKind::Blocker, SAMBAR),
            ME.chooses(DecisionKind::TriggerOrder, ONSLAUGHT),
            stack(2),
            Resolve,
            Resolve,
            THEM.life(18),
            ME.life(20),
        ]),
    Scenario::new("An attack that nobody blocks costs nobody life for blocking")
        .battlefield(P0, &[SAMBAR, SWAMP, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[ONSLAUGHT])
        .actions(&[
            ME.casts(ONSLAUGHT),
            ME.targets(BEARS),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SAMBAR),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
            ME.life(20),
        ]),
];

/// "Whenever you discard one or more nonland cards, you may exile one of them from your
/// graveyard. If you do, you may cast it this turn."
const DISCARDS: &[Scenario] = &[
    Scenario::new("One of two nonland cards discarded together is exiled and cast")
        .interaction(&[LOOTING, BOLT])
        .battlefield(P0, &[THEORIST, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[LOOTING, BOLT, BEARS])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(LOOTING),
            Resolve,
            ME.picks(BOLT),
            ME.picks(BEARS),
            stack(1),
            Resolve,
            ME.yes(),
            ME.picks(BOLT),
            ME.has(Zone::Exile, BOLT, 1),
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
        ]),
    Scenario::new("Of a land and a nonland card discarded together only the nonland is offered")
        .interaction(&[LOOTING, BOLT])
        .battlefield(P0, &[THEORIST, MOUNTAIN])
        .hand(P0, &[LOOTING, BOLT, SWAMP])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(LOOTING),
            Resolve,
            ME.picks(BOLT),
            ME.picks(SWAMP),
            stack(1),
            Resolve,
            ME.yes(),
            ME.has(Zone::Exile, BOLT, 1),
            ME.has(Zone::Graveyard, SWAMP, 1),
        ]),
    Scenario::new("Discarding only lands triggers nothing")
        .interaction(&[LOOTING])
        .battlefield(P0, &[THEORIST, MOUNTAIN])
        .hand(P0, &[LOOTING, SWAMP, PLAINS])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(LOOTING),
            Resolve,
            ME.picks(SWAMP),
            ME.picks(PLAINS),
            stack(0),
        ]),
    Scenario::new("Two cards discarded in the cleanup step are one discard")
        .interaction(&[BOLT])
        .battlefield(P0, &[THEORIST])
        .hand(
            P0,
            &[BOLT, BEARS, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP],
        )
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(1, TurnStep::End),
            ME.passes(),
            ME.picks(BOLT),
            ME.picks(BEARS),
            stack(1),
            Resolve,
            ME.yes(),
            ME.picks(BEARS),
            ME.has(Zone::Exile, BEARS, 1),
            ME.has(Zone::Graveyard, BOLT, 1),
        ]),
    Scenario::new("Attacking, a card discarded with {1} draws a card and may be exiled")
        .interaction(&[BOLT])
        .battlefield(P0, &[THEORIST, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[BOLT])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(THEORIST),
            stack(1),
            Resolve,
            ME.yes(),
            ME.has(Zone::Hand, ISLAND, 1),
            stack(1),
            Resolve,
            ME.yes(),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
        ]),
];

/// A three-seat Commander game, as the library's multiplayer scenarios play it.
const POD: Scenario = Scenario::new("pod")
    .seats(3)
    .format(GameFormat::Commander)
    .command_zone(P0, &[names::ADELINE_RESPLENDENT_CATHAR])
    .command_zone(P1, &[names::URZA_LORD_HIGH_ARTIFICER])
    .command_zone(P2, &[names::REKI_THE_HISTORY_OF_KAMIGAWA])
    .interaction(&[
        names::ADELINE_RESPLENDENT_CATHAR,
        names::URZA_LORD_HIGH_ARTIFICER,
        names::REKI_THE_HISTORY_OF_KAMIGAWA,
        names::ELSPETH_KNIGHT_ERRANT,
    ]);

const ELSPETH: &str = names::ELSPETH_KNIGHT_ERRANT;

const THIRD: Player = Player(P2);

const fn attacks(attacker: Player, defender: Player) -> Action {
    attacker.answers(
        DecisionKind::AttackTarget,
        Pick::Player {
            player: defender.seat(),
        },
    )
}

/// "Whenever an opponent attacks one or more planeswalkers you control, put a loyalty counter on
/// each planeswalker you control."
const PLANESWALKERS: &[Scenario] = &[
    Scenario::new("Two attackers of one planeswalker trigger Mila once for every planeswalker")
        .interaction(&[ELSPETH])
        .at(2, P1, TurnStep::PrecombatMain)
        .permanents(
            P0,
            &[
                Permanent::new(MILA).tapped(),
                Permanent::new(JACE),
                Permanent::new(ELSPETH),
            ],
        )
        .battlefield(P1, &[BEARS, SAMBAR])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(BEARS),
            THEM.chooses(DecisionKind::AttackTarget, JACE),
            THEM.attacks_with(SAMBAR),
            THEM.chooses(DecisionKind::AttackTarget, JACE),
            advance_to(2, TurnStep::DeclareAttackers),
            stack(1),
            Resolve,
            ME.has_loyalty(JACE, 4),
            ME.has_loyalty(ELSPETH, 5),
        ]),
    Scenario::new("An attack on the player alone gives no loyalty counter")
        .at(2, P1, TurnStep::PrecombatMain)
        .permanents(P0, &[Permanent::new(MILA).tapped(), Permanent::new(JACE)])
        .battlefield(P1, &[BEARS])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(BEARS),
            THEM.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
            advance_to(2, TurnStep::PostcombatMain),
            ME.has_loyalty(JACE, 3),
            ME.life(18),
        ]),
    POD.titled("An attack on another player's planeswalker gives no loyalty counter")
        .at(2, P1, TurnStep::PrecombatMain)
        .permanents(P0, &[Permanent::new(MILA).tapped(), Permanent::new(JACE)])
        .battlefield(P2, &[ELSPETH])
        .battlefield(P1, &[BEARS, SAMBAR])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(BEARS),
            THEM.chooses(DecisionKind::AttackTarget, ELSPETH),
            THEM.attacks_with(SAMBAR),
            attacks(THEM, THIRD),
            advance_to(2, TurnStep::PostcombatMain),
            ME.has_loyalty(JACE, 3),
        ]),
    Scenario::new("Lukka draws two for a creature card discarded and returns it with haste")
        .battlefield(
            P0,
            &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .hand(P0, &[MILA, BEARS])
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts_face(MILA, FaceIx::BACK),
            Resolve,
            ME.activates(LUKKA, 0),
            Resolve,
            ME.yes(),
            ME.has_cards(Zone::Hand, 2),
            ME.has_loyalty(LUKKA, 6),
            advance_to(3, TurnStep::PrecombatMain),
            ME.activates(LUKKA, 1),
            Resolve,
            ME.controls(BEARS, 1),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(5, TurnStep::Draw),
            THEM.life(18),
            ME.has(Zone::Exile, BEARS, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (PROCTOR, ENTRIES),
    (SPAWN, OWN_ENTRIES),
    (ONSLAUGHT, BLOCKS),
    (THEORIST, DISCARDS),
    (MILA, PLANESWALKERS),
];
