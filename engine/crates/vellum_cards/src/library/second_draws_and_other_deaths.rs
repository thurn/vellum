//! Abilities that trigger an additional time because a player drew a card
//! ([`vellum_card::TriggerCause::CardDrawn`]) or because you cast or copied a spell
//! ([`vellum_card::TriggerCause::CastOrCopySpell`]), one ability that an opponent's attack, second draw or
//! second spell triggers, and "until end of turn, whenever another creature dies", a delayed ability
//! that leaves out only the permanent that made it.

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use super::multiplayer::attacks;
use crate::names;

const KRANG: &str = names::KRANG_THE_ALL_POWERFUL;
const PAIRS: &str = names::TROUBLE_IN_PAIRS;
const SEAWEED: &str = names::ELECTRIC_SEAWEED;
const VEYRAN: &str = names::VEYRAN_VOICE_OF_DUALITY;

/// "Draw two cards."
const DIVINATION: &str = names::DIVINATION;
/// "Draw a card."
const REACH: &str = names::REACH_THROUGH_MISTS;
/// "Whenever you draw a card, you gain 1 life."
const CHIMERA: &str = names::HORIZON_CHIMERA;
const WARP: &str = names::TIME_WARP;
const BEARS: &str = names::GRIZZLY_BEARS;
const LIONS: &str = names::SAVANNAH_LIONS;
/// A 0/4 Wall.
const WALL: &str = names::ANGELIC_WALL;
const MURDER: &str = names::MURDER;
const DAMNATION: &str = names::DAMNATION;
const TEYSA: &str = names::TEYSA_KARLOV;
const TRAP: &str = names::BOOBY_TRAP;
const SHOCK: &str = names::SHOCK;
const TWINCAST: &str = names::TWINCAST;
const TREASON: &str = names::ACT_OF_TREASON;
/// "You may copy the exiled card. If you do, you may cast the copy without paying its mana cost."
const SCEPTER: &str = names::ISOCHRON_SCEPTER;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;

const MAIN: TurnStep = TurnStep::PrecombatMain;

/// A draw causes the ability to trigger, and it triggers once more for each permanent that says so
/// ([CR 603.2d]): "determine how many times it should trigger, then that ability triggers that many
/// times." Krang's own ability is one of them.
///
/// [CR 603.2d]: https://yawgatog.com/resources/magic-rules/#R6032d
pub const DRAWN: &[Scenario] = &[
    Scenario::new("two cards drawn at once hold one second card, which triggers Krang twice")
        .interaction(&[DIVINATION])
        .battlefield(P0, &[KRANG, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[DIVINATION])
        .library(P0, &[PLAINS; 3])
        .actions(&[
            ME.casts(DIVINATION),
            Resolve,
            stack(2),
            Resolve,
            Resolve,
            ME.pt(KRANG, 5, 5),
        ]),
    Scenario::new("an opponent's second card triggers Krang twice too")
        .at(2, P1, MAIN)
        .interaction(&[DIVINATION])
        .battlefield(P0, &[KRANG])
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND])
        .hand(P1, &[DIVINATION])
        .library(P1, &[PLAINS; 3])
        .actions(&[
            THEM.casts(DIVINATION),
            Resolve,
            stack(2),
            Resolve,
            Resolve,
            ME.pt(KRANG, 5, 5),
        ]),
    Scenario::new("Krang has another permanent's draw ability trigger again")
        .interaction(&[REACH, CHIMERA])
        .battlefield(P0, &[KRANG, CHIMERA, ISLAND])
        .hand(P0, &[REACH])
        .library(P0, &[PLAINS; 3])
        .actions(&[
            ME.casts(REACH),
            Resolve,
            stack(2),
            Resolve,
            Resolve,
            ME.life(22),
            ME.pt(KRANG, 3, 3),
        ]),
    Scenario::new("drawing the card that Booby Trap named is a draw too")
        .interaction(&[TRAP, REACH])
        .battlefield(P0, &[KRANG, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P0, &[TRAP])
        // With a second one to cast, the first waits on the stack for the players to pass.
        .hand(P1, &[REACH, REACH])
        .library(P1, &[BEARS, PLAINS, PLAINS])
        .actions(&[
            ME.casts(TRAP),
            Resolve,
            ME.names(BEARS),
            THEM.casts(REACH),
            Resolve,
            stack(2),
            Resolve,
            THEM.life(10),
        ]),
    Scenario::new("Krang leaves an opponent's draw ability alone")
        .at(2, P1, MAIN)
        .interaction(&[REACH, CHIMERA])
        .battlefield(P0, &[KRANG])
        .battlefield(P1, &[CHIMERA, ISLAND])
        .hand(P1, &[REACH])
        .library(P1, &[PLAINS; 3])
        .actions(&[THEM.casts(REACH), Resolve, stack(1), Resolve, THEM.life(21)]),
];

/// Casting a spell and putting a copy of one on the stack each cause the ability to trigger
/// ([CR 707.10]): "a copy of a spell isn't cast". Only what the controller of Veyran casts or copies
/// does, and only for the abilities of permanents they control.
///
/// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
pub const CAST_OR_COPIED: &[Scenario] = &[
    Scenario::new("a spell, the spell that copies it and the copy each trigger Veyran twice")
        .interaction(&[SHOCK, TWINCAST])
        .battlefield(P0, &[VEYRAN, MOUNTAIN, ISLAND, ISLAND])
        .hand(P0, &[SHOCK, TWINCAST])
        .actions(&[
            ME.casts(SHOCK),
            ME.targets_player(THEM),
            stack(3),
            ME.casts(TWINCAST),
            stack(6),
            Resolve,
            Resolve,
            ME.pt(VEYRAN, 4, 4),
            Resolve,
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            ME.pt(VEYRAN, 6, 6),
        ]),
    Scenario::new("copying an exiled card triggers nothing, and casting that copy does")
        .interaction(&[SHOCK, SCEPTER])
        .battlefield(P0, &[VEYRAN, ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[SCEPTER, SHOCK])
        .actions(&[
            ME.casts(SCEPTER),
            Resolve,
            Resolve,
            ME.yes(),
            ME.pt(VEYRAN, 2, 2),
            ME.activates(SCEPTER, 1),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, SHOCK),
            ME.targets_player(THEM),
            stack(3),
            Resolve,
            Resolve,
            ME.pt(VEYRAN, 4, 4),
        ]),
    Scenario::new("a player who takes Veyran has their own abilities trigger again")
        .at(2, P1, MAIN)
        .interaction(&[TREASON, SHOCK])
        .battlefield(P0, &[VEYRAN])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P1, &[TREASON, SHOCK])
        .actions(&[
            THEM.casts(TREASON),
            Resolve,
            THEM.controls(VEYRAN, 1),
            THEM.casts(SHOCK),
            THEM.targets_player(ME),
            stack(3),
            Resolve,
            Resolve,
            THEM.pt(VEYRAN, 4, 4),
        ]),
    Scenario::new("another player's copy of your spell triggers nothing of yours again")
        .seats(3)
        .interaction(&[SHOCK, TWINCAST])
        .battlefield(P0, &[VEYRAN, MOUNTAIN])
        .hand(P0, &[SHOCK])
        .battlefield(P2, &[ISLAND, ISLAND])
        .hand(P2, &[TWINCAST])
        .actions(&[
            ME.casts(SHOCK),
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            ME.pt(VEYRAN, 4, 4),
            ME.passes(),
            Player(P2).casts(TWINCAST),
            Resolve,
            Player(P2).targets_player(ME),
            Resolve,
            ME.life(18),
            ME.pt(VEYRAN, 4, 4),
        ]),
];

const TABLE: Scenario = Scenario::setup()
    .seats(3)
    .battlefield(P0, &[PAIRS])
    .library(P0, &[PLAINS; 4])
    .library(P1, &[PLAINS; 4])
    .library(P2, &[PLAINS; 4]);

/// One ability with three events, each about one opponent at a time.
pub const PAIRED: &[Scenario] = &[
    Scenario::new("an opponent's two attackers draw one card")
        .at(2, P1, TurnStep::BeginningOfCombat)
        .interaction(&[LIONS])
        .battlefield(P0, &[PAIRS])
        .battlefield(P1, &[BEARS, LIONS])
        .library(P0, &[PLAINS; 3])
        .actions(&[
            THEM.attacks_with(BEARS),
            THEM.attacks_with(LIONS),
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("an opponent's second spell and second card on your turn draw a card each")
        .interaction(&[REACH])
        .battlefield(P0, &[PAIRS])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[REACH, REACH])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .actions(&[
            THEM.casts(REACH),
            THEM.casts(REACH),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
            Resolve,
            Resolve,
            ME.has_cards(Zone::Hand, 2),
        ]),
    Scenario::new("you take the extra turn that your own spell gives")
        .interaction(&[WARP])
        .battlefield(P0, &[PAIRS, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[WARP])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .actions(&[
            ME.casts(WARP),
            ME.targets_player(ME),
            Resolve,
            advance_to(2, MAIN),
            ME.has_cards(Zone::Hand, 1),
            THEM.has_cards(Zone::Hand, 0),
        ]),
    TABLE
        .titled("an opponent's extra turn is skipped and the third player's turn is next")
        .at(2, P1, MAIN)
        .interaction(&[WARP])
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P1, &[WARP])
        .actions(&[
            Player(P1).casts(WARP),
            Player(P1).targets_player(Player(P1)),
            Resolve,
            advance_to(3, MAIN),
            Player(P1).has_cards(Zone::Hand, 0),
            Player(P2).has_cards(Zone::Hand, 1),
        ]),
    TABLE
        .titled("an attack split between two players has no pair of creatures attacking you")
        .at(2, P1, TurnStep::BeginningOfCombat)
        .interaction(&[LIONS])
        .battlefield(P1, &[BEARS, LIONS])
        .actions(&[
            Player(P1).attacks_with(BEARS),
            attacks(Player(P1), ME),
            Player(P1).attacks_with(LIONS),
            attacks(Player(P1), Player(P2)),
            stack(0),
            ME.has_cards(Zone::Hand, 0),
        ]),
    TABLE
        .titled("the first spells and cards of two opponents are no pair")
        .at(2, P1, MAIN)
        .interaction(&[REACH])
        .battlefield(P1, &[ISLAND, ISLAND])
        .battlefield(P2, &[ISLAND])
        .hand(P1, &[REACH, REACH])
        .hand(P2, &[REACH])
        .actions(&[
            Player(P1).casts(REACH),
            Player(P1).passes(),
            Player(P2).casts(REACH),
            stack(2),
            Resolve,
            Resolve,
            stack(0),
            ME.has_cards(Zone::Hand, 0),
            Player(P1).casts(REACH),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
            Resolve,
            Resolve,
            ME.has_cards(Zone::Hand, 2),
        ]),
];

/// The Seaweed can be cast, and everything it may meet too.
const GARDEN: Scenario = Scenario::setup()
    .battlefield(
        P0,
        &[
            MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, SWAMP, SWAMP, SWAMP, SWAMP, PLAINS, MOUNTAIN,
        ],
    )
    .battlefield(P1, &[BEARS, LIONS, WALL])
    .library(P0, &[PLAINS; 3])
    .library(P1, &[PLAINS; 3]);

/// The ability lasts for the turn and triggers on each death ([CR 603.7b]): "A delayed triggered
/// ability will trigger only once—the next time its trigger event occurs—unless it has a stated
/// duration, such as “this turn.”" It looks back in time, so creatures that die with the one that
/// made it count ([CR 603.10a]): "Some zone-change triggers look back in time." That a permanent
/// which left and returned is another creature is a test of `vellum_rules_tests`
/// (`a_source_that_left_and_returned_is_another_creature`), because `XMage` and Forge both compare the
/// card and not the object.
///
/// [CR 603.7b]: https://yawgatog.com/resources/magic-rules/#R6037b
/// [CR 603.10a]: https://yawgatog.com/resources/magic-rules/#R60310a
pub const ANOTHER_DIES: &[Scenario] = &[
    GARDEN
        .titled("each creature that dies triggers it, and no Wall is damaged")
        .interaction(&[LIONS, WALL, MURDER, SHOCK])
        .hand(P0, &[SEAWEED, MURDER, SHOCK])
        .actions(&[
            ME.casts(SEAWEED),
            Resolve,
            Resolve,
            ME.casts(MURDER),
            ME.targets(BEARS),
            Resolve,
            stack(1),
            Resolve,
            THEM.controls(LIONS, 0),
            stack(1),
            Resolve,
            stack(0),
            ME.casts(SHOCK),
            ME.targets(WALL),
            Resolve,
            THEM.controls(WALL, 1),
            ME.controls(SEAWEED, 1),
        ]),
    GARDEN
        .titled("its own death does not trigger it")
        .interaction(&[LIONS, WALL, MURDER])
        .hand(P0, &[SEAWEED, MURDER])
        .actions(&[
            ME.casts(SEAWEED),
            Resolve,
            Resolve,
            ME.casts(MURDER),
            ME.targets(SEAWEED),
            Resolve,
            stack(0),
            THEM.controls(LIONS, 1),
        ]),
    GARDEN
        .titled("the creatures that die with it each trigger it")
        .interaction(&[LIONS, DAMNATION, SHOCK])
        .battlefield(
            P0,
            &[
                MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, SWAMP, SWAMP,
                SWAMP, SWAMP,
            ],
        )
        .battlefield(P1, &[BEARS, LIONS])
        // A spell to cast stops the abilities from resolving before they are counted.
        .hand(P0, &[SEAWEED, DAMNATION, SHOCK])
        .actions(&[
            ME.casts(SEAWEED),
            Resolve,
            Resolve,
            ME.casts(DAMNATION),
            Resolve,
            ME.has(Zone::Graveyard, SEAWEED, 1),
            ME.chooses(DecisionKind::TriggerOrder, SEAWEED),
            stack(2),
        ]),
    // It is no ability of the Seaweed's, so nothing makes it trigger again.
    GARDEN
        .titled("Teysa Karlov does not have a delayed ability trigger again")
        .interaction(&[LIONS, WALL, TEYSA, MURDER])
        .battlefield(
            P0,
            &[
                TEYSA, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, SWAMP, SWAMP, SWAMP,
            ],
        )
        .hand(P0, &[SEAWEED, MURDER])
        .actions(&[
            ME.casts(SEAWEED),
            Resolve,
            Resolve,
            ME.casts(MURDER),
            ME.targets(BEARS),
            Resolve,
            stack(1),
        ]),
    GARDEN
        .titled("it ends with the turn")
        .interaction(&[LIONS, WALL, MURDER])
        .hand(P0, &[SEAWEED, MURDER])
        .actions(&[
            ME.casts(SEAWEED),
            Resolve,
            Resolve,
            advance_to(2, MAIN),
            THEM.passes(),
            ME.casts(MURDER),
            ME.targets(BEARS),
            Resolve,
            stack(0),
            THEM.controls(LIONS, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (KRANG, DRAWN),
    (VEYRAN, CAST_OR_COPIED),
    (PAIRS, PAIRED),
    (SEAWEED, ANOTHER_DIES),
];
