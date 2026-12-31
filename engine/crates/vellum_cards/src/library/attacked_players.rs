//! Protection from attacks, casting and destruction: a player whom no creature can attack this
//! turn ([CR 508.1c]), opponents who can't cast spells because they attacked ([CR 508.6]), and one
//! creature spared for each player ([CR 608.2e]).
//!
//! [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
//! [CR 508.6]: https://yawgatog.com/resources/magic-rules/#R5086
//! [CR 608.2e]: https://yawgatog.com/resources/magic-rules/#R6082e

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, GameFormat, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props};

mod by_opponent;

/// "For each player, choose a creature with power 2 or less that player controls. Then destroy all
/// creatures except creatures chosen this way." It becomes a 5/3 that protects its controller.
const BRIDGE: &str = names::UNSTABLE_GLYPHBRIDGE;
const GOLEM: &str = "Sandswirl Wanderglyph";

/// A 2/1, a 2/2, a 3/1 with flying and a 3/3.
const ELK: &str = props::VANILLA.card;
const BEARS: &str = props::GREEN_CREATURE.card;
const SPIRIT: &str = props::FLIER.card;
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;
const WALKER: &str = props::PLANESWALKER.card;
const BOUNCE: &str = props::REMOVAL.card;
/// A creature with flash.
const BLADE: &str = props::FLASH_CREATURE.card;
const SIEGE: &str = names::INVASION_OF_ZENDIKAR;
const WURM: &str = names::CRAW_WURM;
const ISLAND: &str = names::ISLAND;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;
const FOREST: &str = names::FOREST;

/// Player 0 has the back face, tapped so that it doesn't ask to block.
const PROTECTED: Scenario =
    Scenario::setup().permanents(P0, &[Permanent::new(BRIDGE).transformed().tapped()]);

/// "Whenever an opponent casts a spell during their turn, they can't attack you or planeswalkers
/// you control this turn."
const CANT_BE_ATTACKED: &[Scenario] = &[
    PROTECTED
        .titled("an opponent who cast a spell in their turn can attack only a battle")
        .interaction(&[SIEGE])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[WALKER])
        .battlefield(P1, &[ELK, SIEGE, FOREST, FOREST])
        .hand(P1, &[BEARS])
        .actions(&[
            THEM.casts(BEARS),
            stack(2),
            Resolve,
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            // The battle is the one thing left to attack, so nothing is asked.
            THEM.attacks_with(ELK),
            advance_to(2, TurnStep::DeclareAttackers),
            THEM.attacking(ELK, 1),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(20),
            ME.has_loyalty(WALKER, 3),
        ]),
    // The protection has begun, so that the Golem is gone changes nothing.
    PROTECTED
        .titled("the protection lasts though its source has left")
        .interaction(&[SIEGE])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P1, &[ELK, SIEGE, ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P1, &[BOUNCE])
        .actions(&[
            // The Golem is the only target.
            THEM.casts(BOUNCE),
            stack(2),
            Resolve,
            Resolve,
            ME.controls(GOLEM, 0),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(ELK),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(20),
        ]),
    PROTECTED
        .titled("a spell that an opponent casts in your turn protects nobody")
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP])
        // What it could cast keeps player 0 deciding.
        .hand(P0, &[BOUNCE])
        .hand(P1, &[BLADE])
        .actions(&[
            ME.passes(),
            THEM.casts(BLADE),
            Resolve,
            THEM.controls(BLADE, 1),
            stack(0),
        ]),
];

/// "Each opponent who attacked you or a planeswalker you control this turn can't cast spells." The
/// land in hand keeps the opponent deciding, with it alone or with a spell too.
const CANT_CAST: &[Scenario] = &[
    PROTECTED
        .titled("an opponent who attacked you can't cast spells for the rest of the turn")
        .at(2, P1, TurnStep::BeginningOfCombat)
        .battlefield(P1, &[SPIRIT, FOREST, FOREST])
        .hand(P1, &[BEARS, FOREST])
        .actions(&[
            THEM.attacks_with(SPIRIT),
            advance_to(2, TurnStep::PostcombatMain),
            // Pass and the land.
            THEM.deciding(DecisionKind::Priority, 2),
            // The turn is over, and with it the prohibition.
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(4, TurnStep::PrecombatMain),
            THEM.casts(BEARS),
        ]),
    PROTECTED
        .titled("an opponent who attacked your planeswalker can't cast spells either")
        .at(2, P1, TurnStep::BeginningOfCombat)
        .battlefield(P0, &[WALKER])
        .battlefield(P1, &[SPIRIT, FOREST, FOREST])
        .hand(P1, &[BEARS, FOREST])
        .actions(&[
            THEM.attacks_with(SPIRIT),
            THEM.chooses(DecisionKind::AttackTarget, WALKER),
            advance_to(2, TurnStep::PostcombatMain),
            THEM.deciding(DecisionKind::Priority, 2),
        ]),
    PROTECTED
        .titled("an opponent who attacked a battle still casts spells")
        .interaction(&[SIEGE])
        .at(2, P1, TurnStep::BeginningOfCombat)
        .battlefield(P1, &[ELK, SIEGE, FOREST, FOREST])
        .hand(P1, &[BEARS])
        .actions(&[
            THEM.attacks_with(ELK),
            THEM.chooses(DecisionKind::AttackTarget, SIEGE),
            advance_to(2, TurnStep::PostcombatMain),
            THEM.casts(BEARS),
            Resolve,
            Resolve,
            THEM.controls(BEARS, 1),
        ]),
    // The rule is its static ability's, so it ends with it.
    PROTECTED
        .titled("an opponent who attacked casts again once the Golem has died")
        .permanents(P0, &[Permanent::new(BRIDGE).transformed()])
        .at(2, P1, TurnStep::BeginningOfCombat)
        .battlefield(P1, &[WOLF, FOREST, FOREST])
        .hand(P1, &[BEARS])
        .actions(&[
            THEM.attacks_with(WOLF),
            ME.chooses(DecisionKind::Blocker, GOLEM),
            advance_to(2, TurnStep::PostcombatMain),
            ME.controls(GOLEM, 0),
            THEM.casts(BEARS),
            Resolve,
            THEM.controls(BEARS, 1),
        ]),
];

/// A game of three in the second player's turn, in which player 0 has the Golem.
const THREE_PLAYERS: Scenario = PROTECTED
    .seats(3)
    .format(GameFormat::Commander)
    .command_zone(P0, &[ELK])
    .command_zone(P1, &[ELK])
    .command_zone(P2, &[ELK])
    .library(P0, &[PLAINS, PLAINS])
    .library(P1, &[PLAINS, PLAINS])
    .library(P2, &[PLAINS, PLAINS]);

const fn attacks(attacker: Player, defender: Player) -> Action {
    attacker.answers(
        DecisionKind::AttackTarget,
        Pick::Player {
            player: defender.seat(),
        },
    )
}

/// With another player to attack, one who cast a spell attacks that player, and one who attacked
/// that player casts spells.
const ANOTHER_PLAYER: &[Scenario] = &[
    THREE_PLAYERS
        .titled("an opponent who cast a spell attacks another player and casts again")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P1, &[SPIRIT, FOREST, FOREST, FOREST, FOREST])
        .hand(P1, &[BEARS, BEARS])
        .actions(&[
            Player(P1).casts(BEARS),
            Resolve,
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            Player(P1).passes(),
            // Player 2 is the one player left to attack.
            Player(P1).attacks_with(SPIRIT),
            advance_to(2, TurnStep::PostcombatMain),
            Player(P0).life(40),
            Player(P2).life(37),
            Player(P1).casts(BEARS),
            Resolve,
            Resolve,
            Player(P1).controls(BEARS, 2),
        ]),
    THREE_PLAYERS
        .titled("only the opponent who attacked its controller can't cast spells")
        .at(2, P1, TurnStep::BeginningOfCombat)
        .battlefield(P1, &[SPIRIT, FOREST, FOREST])
        .hand(P1, &[BEARS, FOREST])
        .actions(&[
            Player(P1).attacks_with(SPIRIT),
            attacks(Player(P1), Player(P0)),
            advance_to(2, TurnStep::PostcombatMain),
            Player(P1).deciding(DecisionKind::Priority, 2),
        ]),
];

const FIVE_PLAINS: [&str; 5] = [PLAINS; 5];

/// The controller chooses for every player, themselves too. The picks are not targets.
const ONE_SPARED_FOR_EACH: &[Scenario] = &[
    Scenario::new("a creature of each player with power 2 or less is spared")
        .battlefield(P0, &FIVE_PLAINS)
        .permanents(P0, &[Permanent::new(ELK), Permanent::new(WOLF)])
        .battlefield(P1, &[ELK, BEARS, SPIRIT])
        .hand(P0, &[BRIDGE])
        .actions(&[
            ME.casts(BRIDGE),
            Resolve,
            Resolve,
            ME.picks(BEARS),
            ME.controls(ELK, 1),
            ME.controls(WOLF, 0),
            THEM.controls(BEARS, 1),
            THEM.controls(ELK, 0),
            THEM.controls(SPIRIT, 0),
        ]),
    Scenario::new("every creature is destroyed when none has power 2 or less")
        .battlefield(P0, &FIVE_PLAINS)
        .permanents(P0, &[Permanent::new(WOLF)])
        .battlefield(P1, &[SPIRIT, WOLF])
        .hand(P0, &[BRIDGE])
        .actions(&[
            ME.casts(BRIDGE),
            Resolve,
            Resolve,
            ME.controls(WOLF, 0),
            THEM.controls(SPIRIT, 0),
            THEM.controls(WOLF, 0),
        ]),
    Scenario::new("a creature is spared for each of three players who has one")
        .seats(3)
        .format(GameFormat::Commander)
        .command_zone(P0, &[ELK])
        .command_zone(P1, &[ELK])
        .command_zone(P2, &[ELK])
        .library(P0, &[PLAINS, PLAINS])
        .library(P1, &[PLAINS, PLAINS])
        .library(P2, &[PLAINS, PLAINS])
        .battlefield(P0, &FIVE_PLAINS)
        .permanents(P0, &[Permanent::new(WOLF)])
        .battlefield(P1, &[BEARS, SPIRIT])
        .battlefield(P2, &[ELK, BEARS])
        .hand(P0, &[BRIDGE])
        .actions(&[
            Player(P0).casts(BRIDGE),
            Resolve,
            Resolve,
            Player(P0).picks(ELK),
            Player(P0).controls(WOLF, 0),
            Player(P1).controls(BEARS, 1),
            Player(P1).controls(SPIRIT, 0),
            Player(P2).controls(ELK, 1),
            Player(P2).controls(BEARS, 0),
        ]),
    Scenario::new("an artifact that craft returns was not cast and destroys nothing")
        .battlefield(
            P0,
            &[
                BRIDGE,
                props::ARTIFACT.card,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
            ],
        )
        .battlefield(P1, &[SPIRIT])
        .actions(&[
            ME.activates(BRIDGE, 1),
            Resolve,
            ME.controls(GOLEM, 1),
            ME.has(Zone::Exile, props::ARTIFACT.card, 1),
            stack(0),
            THEM.controls(SPIRIT, 1),
        ]),
];

/// "Whenever you attack a player with one or more creatures with power 4 or greater, draw a card"
/// triggers for each player attacked, and says nothing of which player it is about. Its two
/// triggers are alike, so nobody is asked for their order.
const NAMELESS_ATTACKED_PLAYERS: &[Scenario] =
    &[
        Scenario::new("two attacked players that an ability does not name give no order to choose")
            .seats(3)
            .battlefield(P0, &[names::BITTER_WORK, WURM, WURM])
            .library(P0, &[ISLAND, ISLAND])
            .actions(&[
                ME.attacks_with(WURM),
                attacks(ME, THEM),
                ME.attacks_with(WURM),
                attacks(ME, Player(P2)),
                advance_to(1, TurnStep::PostcombatMain),
                ME.has(Zone::Hand, ISLAND, 2),
            ]),
    ];

/// A requirement to attack a player the setup noted, obeyed by attacking that one.
const NOTED_PLAYER: &[Scenario] =
    &[
        Scenario::new("A creature attacks a player its controller noted while drafting")
            .seats(3)
            .noted_draft(
                P0,
                &[vellum_card::DraftNotes {
                    card: names::COGWORK_TRACKER,
                    players: 1 << 2,
                    ..vellum_card::DraftNotes::NONE
                }],
            )
            .battlefield(P0, &[names::COGWORK_TRACKER])
            .actions(&[
                advance_to(1, TurnStep::PostcombatMain),
                Player(P1).life(20),
                Player(P2).life(16),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (BRIDGE, CANT_BE_ATTACKED),
    (BRIDGE, CANT_CAST),
    (BRIDGE, ANOTHER_PLAYER),
    (BRIDGE, ONE_SPARED_FOR_EACH),
    (names::BITTER_WORK, NAMELESS_ATTACKED_PLAYERS),
    (names::AVENGE, by_opponent::ATTACKED_LAST_TURN),
    (names::BREENA_THE_DEMAGOGUE, by_opponent::AHEAD_OF_ANOTHER),
    (names::COVETED_JEWEL, by_opponent::NOBODY_BLOCKED),
    (names::FIREMANE_COMMANDO, by_opponent::NONE_ATTACKED_YOU),
    (names::GALACTUS_DEVOURER_OF_WORLDS, by_opponent::HUNGER),
    (
        names::NILS_DISCIPLINE_ENFORCER,
        by_opponent::TAXED_BY_COUNTERS,
    ),
    (names::SILVER_SURFER_GALACTUSS_HERALD, by_opponent::HERALD),
    (names::COGWORK_TRACKER, NOTED_PLAYER),
];
