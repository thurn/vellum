//! What attacking does for a static ability and for triggers: a static ability that affects the
//! tokens that are attacking, from when each becomes an attacking creature until it is removed
//! from combat (see [CR 508.1k]), one that affects the creatures that attack certain players
//! (see [CR 508.1b]), and abilities that a creature attacking causes to trigger an
//! additional time (see [CR 603.2d]).
//!
//! [CR 508.1b]: https://yawgatog.com/resources/magic-rules/#R5081b
//! [CR 508.1k]: https://yawgatog.com/resources/magic-rules/#R5081k
//! [CR 603.2d]: https://yawgatog.com/resources/magic-rules/#R6032d

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{GameFormat, P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Pick, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const BUTCHER: &str = names::BONE_CAIRN_BUTCHER;
const SKYRIDER: &str = names::STARRY_EYED_SKYRIDER;
const SIEGE: &str = names::WINDCRAG_SIEGE;
const OVIYA: &str = names::OVIYA_AUTOMECH_ARTISAN;

/// "Mobilize 2".
const VOICE: &str = names::VOICE_OF_VICTORY;
/// "At the beginning of combat on your turn, create a 1/1 red Goblin creature token. That token
/// gains haste until end of turn and attacks this combat if able."
const WARBOSS: &str = names::LEGION_WARBOSS;
/// "Whenever a creature attacks, you gain 1 life."
const CAUSE: &str = names::RIGHTEOUS_CAUSE;
/// "Whenever you attack, create a 1/1 red Gremlin creature token."
const HORDECALLER: &str = names::RAZORKIN_HORDECALLER;
/// "Whenever another creature enters, you gain 1 life."
const WARDEN: &str = names::SOUL_WARDEN;
const SWORD: &str = names::SIGILED_SWORD_OF_VALERON;
const SLEEP: &str = names::SLEEP;
/// "{1}, {T}: Tap target artifact, creature, or land."
const ICY: &str = names::ICY_MANIPULATOR;
const CONTROL_MAGIC: &str = names::CONTROL_MAGIC;
const BLINK: &str = names::CLOUDSHIFT;
/// "Flash", a creature its controller can cast at any time.
const ALPHA: &str = names::BRIARPACK_ALPHA;
const ISLAND: &str = names::ISLAND;
const KNIGHT: &str = "Knight Token";
const PREY: &str = names::PREY_UPON;
const MURDER: &str = names::MURDER;
const WALKER: &str = props::PLANESWALKER.card;
const GIANT: &str = names::HILL_GIANT;
const BEARS: &str = names::GRIZZLY_BEARS;
const GOBLIN: &str = "Goblin Token";
const GREMLIN: &str = "Gremlin Token";
const WARRIOR: &str = "Warrior Token";
const FOREST: &str = names::FOREST;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;

/// "Attacking tokens you control have deathtouch."
pub const TOKENS_HAVE_DEATHTOUCH: &[Scenario] = &[
    Scenario::new("a token that entered attacking destroys the larger creature that blocks it")
        .interaction(&[GIANT])
        .battlefield(P0, &[BUTCHER])
        .battlefield(P1, &[GIANT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BUTCHER),
            Resolve,
            ME.attacking(WARRIOR, 2),
            ME.passes(),
            THEM.chooses(DecisionKind::Blocker, GIANT),
            THEM.chooses(DecisionKind::BlockTarget, WARRIOR),
            advance_to(1, TurnStep::PostcombatMain),
            ME.controls(WARRIOR, 1),
            THEM.has(Zone::Graveyard, GIANT, 1),
            THEM.life(15),
        ]),
    Scenario::new("a token declared as an attacker destroys the larger creature that blocks it")
        .interaction(&[WARBOSS, GIANT])
        .battlefield(P0, &[BUTCHER, WARBOSS])
        .battlefield(P1, &[GIANT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            Resolve,
            ME.passes(),
            ME.attacks_with(GOBLIN),
            ME.done_attacking(),
            THEM.chooses(DecisionKind::Blocker, GIANT),
            advance_to(1, TurnStep::PostcombatMain),
            ME.controls(GOBLIN, 0),
            THEM.has(Zone::Graveyard, GIANT, 1),
        ]),
    Scenario::new("a token has no deathtouch once combat is over")
        .interaction(&[PREY, GIANT])
        .battlefield(P0, &[BUTCHER, FOREST])
        .hand(P0, &[PREY])
        .battlefield(P1, &[GIANT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BUTCHER),
            Resolve,
            ME.passes(),
            THEM.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts(PREY),
            ME.targets(WARRIOR),
            Resolve,
            ME.controls(WARRIOR, 1),
            THEM.controls(GIANT, 1),
        ]),
    Scenario::new("an attacking creature that is no token has no deathtouch")
        .interaction(&[GIANT])
        .battlefield(P0, &[BUTCHER, BEARS])
        .battlefield(P1, &[GIANT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.done_attacking(),
            THEM.chooses(DecisionKind::Blocker, GIANT),
            advance_to(1, TurnStep::PostcombatMain),
            ME.controls(BEARS, 0),
            THEM.controls(GIANT, 1),
        ]),
    Scenario::new("an opponent's attacking token has no deathtouch")
        .interaction(&[WARBOSS, GIANT])
        .at(1, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[BUTCHER, GIANT])
        .battlefield(P1, &[WARBOSS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            Resolve,
            THEM.passes(),
            THEM.attacks_with(GOBLIN),
            THEM.done_attacking(),
            ME.chooses(DecisionKind::Blocker, GIANT),
            ME.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.controls(GOBLIN, 0),
            ME.controls(GIANT, 1),
        ]),
];

/// "Attacking tokens you control have flying."
pub const TOKENS_HAVE_FLYING: &[Scenario] = &[
    Scenario::new("a creature without flying can block only the attacker that is no token")
        .interaction(&[VOICE, GIANT])
        .battlefield(P0, &[SKYRIDER, VOICE])
        .battlefield(P1, &[GIANT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(VOICE),
            ME.done_attacking(),
            Resolve,
            ME.attacking(WARRIOR, 2),
            ME.passes(),
            // The Voice is the one attacker it can block, so nothing asks which.
            THEM.chooses(DecisionKind::Blocker, GIANT),
            advance_to(1, TurnStep::PostcombatMain),
            ME.controls(VOICE, 0),
            THEM.life(18),
        ]),
    // Its ruling: "If that happens before the declare blockers step, it may allow those tokens to
    // be blocked by creatures without flying."
    Scenario::new("a creature without flying blocks a token once the source of flying has died")
        .interaction(&[WARBOSS, GIANT, MURDER])
        .battlefield(P0, &[SKYRIDER, WARBOSS])
        .battlefield(P1, &[GIANT, SWAMP, SWAMP, SWAMP])
        .hand(P1, &[MURDER])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            Resolve,
            ME.passes(),
            THEM.passes(),
            ME.attacks_with(GOBLIN),
            ME.done_attacking(),
            THEM.casts(MURDER),
            THEM.targets(SKYRIDER),
            THEM.chooses(DecisionKind::Blocker, GIANT),
            advance_to(1, TurnStep::PostcombatMain),
            ME.controls(GOBLIN, 0),
            THEM.controls(GIANT, 1),
            THEM.life(20),
        ]),
];

/// "Each creature that's attacking one of your opponents has trample." A Hill Giant blocked by
/// Grizzly Bears tramples over them for 1.
pub const ATTACKING_AN_OPPONENT: &[Scenario] = &[
    Scenario::new("a creature attacking your opponent tramples over its blocker")
        .interaction(&[GIANT])
        .battlefield(P0, &[OVIYA, GIANT])
        .battlefield(P1, &[BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GIANT),
            ME.done_attacking(),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.controls(BEARS, 0),
            THEM.life(19),
        ]),
    Scenario::new("an opponent's creature attacking you has no trample")
        .interaction(&[GIANT])
        .at(1, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[OVIYA, BEARS])
        .battlefield(P1, &[GIANT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(GIANT),
            ME.chooses(DecisionKind::Blocker, BEARS),
            ME.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(1, TurnStep::PostcombatMain),
            ME.controls(BEARS, 0),
            ME.life(20),
        ]),
    Scenario::new("a creature attacking your opponent's planeswalker has no trample")
        .interaction(&[GIANT])
        .battlefield(P0, &[OVIYA, GIANT])
        .battlefield(P1, &[BEARS, WALKER])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GIANT),
            ME.chooses(DecisionKind::AttackTarget, WALKER),
            ME.done_attacking(),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.controls(BEARS, 0),
            THEM.has_loyalty(WALKER, 3),
            THEM.life(20),
        ]),
    // CR 102.3: every other player is an opponent, so a creature of one opponent that attacks
    // another has trample.
    Scenario::new("an opponent's creature attacking another of your opponents has trample")
        .interaction(&[
            GIANT,
            names::ADELINE_RESPLENDENT_CATHAR,
            names::URZA_LORD_HIGH_ARTIFICER,
            names::REKI_THE_HISTORY_OF_KAMIGAWA,
        ])
        .seats(3)
        .format(GameFormat::Commander)
        .at(1, P1, TurnStep::PrecombatMain)
        .command_zone(P0, &[names::ADELINE_RESPLENDENT_CATHAR])
        .command_zone(P1, &[names::URZA_LORD_HIGH_ARTIFICER])
        .command_zone(P2, &[names::REKI_THE_HISTORY_OF_KAMIGAWA])
        .battlefield(P0, &[OVIYA])
        .battlefield(P1, &[GIANT])
        .battlefield(P2, &[BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            Player(P1).passes(),
            Player(P1).attacks_with(GIANT),
            Player(P1).answers(DecisionKind::AttackTarget, Pick::Player { player: P2 }),
            Player(P2).chooses(DecisionKind::Blocker, BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            Player(P2).controls(BEARS, 0),
            Player(P2).life(39),
        ]),
];

/// Player 0 can cast Windcrag Siege before combat.
const SIEGE_ENTERS: Scenario = Scenario::new("").hand(P0, &[SIEGE]);

/// "If a creature attacking causes a triggered ability of a permanent you control to trigger, that
/// ability triggers an additional time."
pub const ATTACKING_TRIGGERS_AGAIN: &[Scenario] = &[
    SIEGE_ENTERS
        .titled("whenever this creature attacks triggers twice, and mobilize makes twice as many")
        .interaction(&[VOICE])
        .battlefield(P0, &[VOICE, MOUNTAIN, PLAINS, PLAINS])
        .actions(&[
            ME.casts(SIEGE),
            Resolve,
            ME.chooses_anchor("Mardu"),
            ME.attacks_with(VOICE),
            stack(2),
            Resolve,
            Resolve,
            ME.attacking(WARRIOR, 4),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(15),
        ]),
    SIEGE_ENTERS
        .titled("two Sieges add two triggers")
        .interaction(&[HORDECALLER])
        .battlefield(
            P0,
            &[
                HORDECALLER,
                MOUNTAIN,
                MOUNTAIN,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
            ],
        )
        .hand(P0, &[SIEGE, SIEGE])
        .actions(&[
            ME.casts(SIEGE),
            Resolve,
            ME.chooses_anchor("Mardu"),
            ME.casts(SIEGE),
            Resolve,
            ME.chooses_anchor("Mardu"),
            ME.attacks_with(HORDECALLER),
            stack(3),
            Resolve,
            Resolve,
            Resolve,
            ME.controls(GREMLIN, 3),
        ]),
    SIEGE_ENTERS
        .titled("whenever you attack triggers twice for one declaration of two attackers")
        .interaction(&[HORDECALLER])
        .battlefield(P0, &[HORDECALLER, BEARS, MOUNTAIN, PLAINS, PLAINS])
        .actions(&[
            ME.casts(SIEGE),
            Resolve,
            ME.chooses_anchor("Mardu"),
            ME.attacks_with(HORDECALLER),
            ME.attacks_with(BEARS),
            stack(2),
            Resolve,
            Resolve,
            ME.controls(GREMLIN, 2),
        ]),
    SIEGE_ENTERS
        .titled("an opponent's creature attacking triggers your ability twice")
        .interaction(&[CAUSE])
        .battlefield(P0, &[CAUSE, MOUNTAIN, PLAINS, PLAINS])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(SIEGE),
            Resolve,
            ME.chooses_anchor("Mardu"),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.passes(),
            THEM.attacks_with(BEARS),
            stack(2),
            Resolve,
            Resolve,
            ME.life(22),
        ]),
    SIEGE_ENTERS
        .titled("an opponent's ability triggers once")
        .interaction(&[CAUSE])
        .battlefield(P0, &[BEARS, MOUNTAIN, PLAINS, PLAINS])
        .battlefield(P1, &[CAUSE])
        .actions(&[
            ME.casts(SIEGE),
            Resolve,
            ME.chooses_anchor("Mardu"),
            ME.attacks_with(BEARS),
            stack(1),
            Resolve,
            THEM.life(21),
        ]),
    // CR 508.4: the Warriors were never declared as attackers, so each causes Soul Warden's
    // ability to trigger once, by entering.
    SIEGE_ENTERS
        .titled("a token that enters attacking causes no trigger that is doubled")
        .interaction(&[VOICE, WARDEN])
        .battlefield(P0, &[VOICE, WARDEN, MOUNTAIN, PLAINS, PLAINS])
        .actions(&[
            ME.casts(SIEGE),
            Resolve,
            ME.chooses_anchor("Mardu"),
            ME.attacks_with(VOICE),
            ME.done_attacking(),
            stack(2),
            Resolve,
            ME.chooses(DecisionKind::TriggerOrder, WARDEN),
            stack(3),
            Resolve,
            Resolve,
            ME.life(22),
            Resolve,
            ME.chooses(DecisionKind::TriggerOrder, WARDEN),
            stack(2),
            Resolve,
            Resolve,
            ME.life(24),
        ]),
];

/// "• Jeskai — At the beginning of your upkeep, create a 1/1 red Goblin creature token. It gains
/// lifelink and haste until end of turn."
pub const THE_OTHER_WORD: &[Scenario] = &[
    SIEGE_ENTERS
        .titled("with Jeskai chosen a creature attacking triggers an ability once")
        .interaction(&[VOICE])
        .battlefield(P0, &[VOICE, MOUNTAIN, PLAINS, PLAINS])
        .actions(&[
            ME.casts(SIEGE),
            Resolve,
            ME.chooses_anchor("Jeskai"),
            ME.attacks_with(VOICE),
            stack(1),
            Resolve,
            ME.attacking(WARRIOR, 2),
        ]),
    SIEGE_ENTERS
        .titled("with Jeskai chosen each upkeep's Goblin attacks at once with lifelink")
        .battlefield(P0, &[MOUNTAIN, PLAINS, PLAINS])
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .actions(&[
            ME.casts(SIEGE),
            Resolve,
            ME.chooses_anchor("Jeskai"),
            advance_to(3, TurnStep::PrecombatMain),
            ME.controls(GOBLIN, 1),
            ME.passes(),
            ME.attacks_with(GOBLIN),
            advance_to(3, TurnStep::PostcombatMain),
            THEM.life(19),
            ME.life(21),
        ]),
];

/// "Whenever equipped creature attacks, create a 2/2 white Knight creature token with
/// vigilance that's attacking."
pub const AN_UNTAPPED_ATTACKING_TOKEN: &[Scenario] =
    &[
        Scenario::new("the Knight enters untapped and attacking and was never declared")
            .interaction(&[CAUSE])
            .battlefield(P0, &[SWORD, BEARS, CAUSE, PLAINS, PLAINS, PLAINS])
            .actions(&[
                // The one creature is the only target.
                ME.activates(SWORD, 2),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                // With no other creature to declare, the attack is complete.
                ME.attacks_with(BEARS),
                ME.chooses(DecisionKind::TriggerOrder, SWORD),
                Resolve,
                Resolve,
                ME.attacking(KNIGHT, 1),
                ME.tapped(KNIGHT, 0),
                // Only the declared Bears triggered it.
                ME.life(21),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(14),
            ]),
    ];

/// "Tap all creatures target player controls. Those creatures don't untap during that
/// player's next untap step."
pub const KEPT_TAPPED_FOR_THAT_PLAYER: &[Scenario] = &[
    Scenario::new("a creature tapped already is kept tapped, for one untap step")
        .interaction(&[WARDEN])
        .permanents(P1, &[Permanent::new(BEARS).tapped(), Permanent::new(GIANT)])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, WARDEN])
        .hand(P0, &[SLEEP])
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .actions(&[
            ME.casts(SLEEP),
            ME.targets_player(THEM),
            Resolve,
            THEM.tapped(BEARS, 1),
            THEM.tapped(GIANT, 1),
            ME.tapped(WARDEN, 0),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.tapped(BEARS, 1),
            THEM.tapped(GIANT, 1),
            advance_to(3, TurnStep::PrecombatMain),
            ME.passes(),
            ME.done_attacking(),
            advance_to(4, TurnStep::PrecombatMain),
            THEM.tapped(BEARS, 0),
            THEM.tapped(GIANT, 0),
        ]),
    Scenario::new("a creature that changed control untaps in its new controller's untap step")
        .interaction(&[CONTROL_MAGIC])
        .battlefield(P1, &[GIANT])
        .battlefield(
            P0,
            &[
                ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
            ],
        )
        .hand(P0, &[SLEEP, CONTROL_MAGIC])
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .actions(&[
            ME.casts(SLEEP),
            ME.targets_player(THEM),
            Resolve,
            // The one creature is the only target.
            ME.casts(CONTROL_MAGIC),
            Resolve,
            ME.tapped(GIANT, 1),
            advance_to(3, TurnStep::PrecombatMain),
            ME.tapped(GIANT, 0),
        ]),
    Scenario::new("a blinked creature is a new one and is not kept tapped")
        .interaction(&[BLINK, ICY])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ICY, FOREST])
        .hand(P0, &[SLEEP])
        .battlefield(P1, &[BEARS, PLAINS])
        .hand(P1, &[BLINK])
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .actions(&[
            ME.casts(SLEEP),
            ME.targets_player(THEM),
            Resolve,
            ME.passes(),
            THEM.casts(BLINK),
            Resolve,
            ME.activates(ICY, 0),
            ME.targets(BEARS),
            Resolve,
            THEM.tapped(BEARS, 1),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.tapped(BEARS, 0),
        ]),
    Scenario::new("a creature that arrives later is not kept tapped")
        .interaction(&[ALPHA, ICY])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ICY, FOREST])
        .hand(P0, &[SLEEP])
        .battlefield(P1, &[FOREST, FOREST, FOREST, FOREST])
        .hand(P1, &[ALPHA])
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .actions(&[
            ME.casts(SLEEP),
            ME.targets_player(THEM),
            Resolve,
            ME.passes(),
            THEM.casts(ALPHA),
            Resolve,
            Resolve,
            ME.activates(ICY, 0),
            ME.targets(ALPHA),
            Resolve,
            THEM.tapped(ALPHA, 1),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.tapped(ALPHA, 0),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (BUTCHER, TOKENS_HAVE_DEATHTOUCH),
    (SKYRIDER, TOKENS_HAVE_FLYING),
    (OVIYA, ATTACKING_AN_OPPONENT),
    (SIEGE, ATTACKING_TRIGGERS_AGAIN),
    (SIEGE, THE_OTHER_WORD),
    (SWORD, AN_UNTAPPED_ATTACKING_TOKEN),
    (SLEEP, KEPT_TAPPED_FOR_THAT_PLAYER),
];
