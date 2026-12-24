//! Attacks counted by whom they are made at, permanents whose entering causes nothing to trigger,
//! and a creature that must block: an intervening "if" about the creatures a trigger counted
//! ([CR 603.4]), a static ability that silences entries ([CR 603.6a]) and a requirement to block
//! that names no attacker ([CR 509.1c]).
//!
//! [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
//! [CR 603.4]: https://yawgatog.com/resources/magic-rules/#R6034
//! [CR 603.6a]: https://yawgatog.com/resources/magic-rules/#R6036a

use vellum_card::{CounterKind, FaceIx};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, GameFormat, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const TOMIK: &str = names::TOMIK_WIELDER_OF_LAW;
const THRULL: &str = names::DOORKEEPER_THRULL;
const AMBUSHER: &str = names::CULVERT_AMBUSHER;

const WALKER: &str = props::PLANESWALKER.card;
const BEARS: &str = names::GRIZZLY_BEARS;
const SAMBAR: &str = names::WETLAND_SAMBAR;
const BOLT: &str = names::LIGHTNING_BOLT;
const WARDEN: &str = names::SOUL_WARDEN;
const VISIONARY: &str = names::ELVISH_VISIONARY;
const COURSER: &str = names::COURSER_OF_KRUPHIX;
const CITADEL: &str = names::DARKSTEEL_CITADEL;
const BALLISTA: &str = names::WALKING_BALLISTA;
const ANTHEM: &str = names::GLORIOUS_ANTHEM;
const OPALESCENCE: &str = names::OPALESCENCE;
const SOLDIER: &str = "Soldier Token";
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;

const THIRD: Player = Player(P2);

const fn attacks(attacker: Player, defender: Player) -> Action {
    attacker.answers(
        DecisionKind::AttackTarget,
        Pick::Player {
            player: defender.seat(),
        },
    )
}

/// The opponent's turn, with creatures to attack the player who has the ability.
const fn attacked(name: &'static str) -> Scenario {
    Scenario::new(name)
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P1, &[BEARS, SAMBAR])
        .library(P0, &[ISLAND, ISLAND])
}

/// "Whenever an opponent attacks with creatures, if two or more of those creatures are attacking
/// you and/or planeswalkers you control, that opponent loses 3 life and you draw a card."
pub const TWO_ATTACK_YOU: &[Scenario] = &[
    attacked("Two creatures attacking the player cost their controller 3 life")
        .permanents(P0, &[Permanent::new(TOMIK).tapped()])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(BEARS),
            THEM.attacks_with(SAMBAR),
            advance_to(2, TurnStep::DeclareAttackers),
            stack(1),
            Resolve,
            THEM.life(17),
            ME.has(Zone::Hand, ISLAND, 1),
        ]),
    attacked("A creature attacking the player and one attacking their planeswalker are two")
        .permanents(
            P0,
            &[Permanent::new(TOMIK).tapped(), Permanent::new(WALKER)],
        )
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(BEARS),
            THEM.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
            THEM.attacks_with(SAMBAR),
            THEM.chooses(DecisionKind::AttackTarget, WALKER),
            advance_to(2, TurnStep::DeclareAttackers),
            stack(1),
            Resolve,
            THEM.life(17),
        ]),
    attacked("One creature attacking the player is not enough")
        .permanents(P0, &[Permanent::new(TOMIK).tapped()])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(BEARS),
            THEM.done_attacking(),
            advance_to(2, TurnStep::DeclareAttackers),
            stack(0),
            THEM.life(20),
        ]),
    // CR 603.4: "it checks the stated condition again as it resolves." An attacker that is gone
    // no longer attacks.
    attacked("An attacker destroyed before the ability resolves no longer counts")
        .interaction(&[BOLT])
        .permanents(
            P0,
            &[Permanent::new(TOMIK).tapped(), Permanent::new(MOUNTAIN)],
        )
        .hand(P0, &[BOLT])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            ME.passes(),
            THEM.attacks_with(BEARS),
            THEM.attacks_with(SAMBAR),
            stack(1),
            ME.casts(BOLT),
            ME.targets(BEARS),
            // The spell resolves, and then the ability, which does nothing.
            Resolve,
            stack(0),
            THEM.life(20),
            ME.has(Zone::Hand, ISLAND, 0),
        ]),
    Scenario::new("Two tokens attacking together are two creatures")
        .interaction(&[names::RAISE_THE_ALARM])
        .permanents(P0, &[Permanent::new(TOMIK).tapped()])
        .library(P0, &[ISLAND, ISLAND])
        .battlefield(P1, &[PLAINS, PLAINS])
        .hand(P1, &[names::RAISE_THE_ALARM])
        .actions(&[
            // Nobody can respond, so the tokens are created as it is cast.
            THEM.casts(names::RAISE_THE_ALARM),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(SOLDIER),
            THEM.attacks_with(SOLDIER),
            advance_to(2, TurnStep::DeclareAttackers),
            stack(1),
            Resolve,
            THEM.life(17),
        ]),
    Scenario::new("Creatures attacking another player do not count")
        .seats(3)
        .format(GameFormat::Commander)
        .at(2, P1, TurnStep::PrecombatMain)
        .command_zone(P0, &[names::ADELINE_RESPLENDENT_CATHAR])
        .command_zone(P1, &[names::URZA_LORD_HIGH_ARTIFICER])
        .command_zone(P2, &[names::REKI_THE_HISTORY_OF_KAMIGAWA])
        .interaction(&[
            names::ADELINE_RESPLENDENT_CATHAR,
            names::URZA_LORD_HIGH_ARTIFICER,
            names::REKI_THE_HISTORY_OF_KAMIGAWA,
        ])
        .permanents(P0, &[Permanent::new(TOMIK).tapped()])
        .battlefield(P1, &[BEARS, SAMBAR])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(BEARS),
            attacks(THEM, ME),
            THEM.attacks_with(SAMBAR),
            attacks(THEM, THIRD),
            stack(0),
            THEM.life(40),
        ]),
];

/// "Affinity for planeswalkers": one planeswalker pays for the generic mana, so the two lands are
/// enough.
pub const AFFINITY_FOR_PLANESWALKERS: &[Scenario] =
    &[
        Scenario::new("A planeswalker makes the spell cost one less mana")
            .battlefield(P0, &[WALKER, PLAINS, names::SWAMP])
            .hand(P0, &[TOMIK])
            .actions(&[ME.casts(TOMIK), Resolve, ME.controls(TOMIK, 1)]),
    ];

/// "Artifacts and creatures entering don't cause abilities to trigger."
pub const SILENT_ENTRIES: &[Scenario] = &[
    // CR 603.6a: the newcomers are among the permanents that are checked.
    Scenario::new("The creature that silences entries silences its own")
        .interaction(&[WARDEN])
        .battlefield(P0, &[WARDEN, PLAINS, PLAINS])
        .hand(P0, &[THRULL])
        .actions(&[ME.casts(THRULL), Resolve, stack(0), ME.life(20)]),
    Scenario::new("A creature's own enters ability doesn't trigger")
        .interaction(&[VISIONARY])
        .battlefield(P0, &[THRULL, FOREST, FOREST])
        .hand(P0, &[VISIONARY])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(VISIONARY),
            Resolve,
            stack(0),
            ME.controls(VISIONARY, 1),
            ME.has(Zone::Hand, ISLAND, 0),
        ]),
    Scenario::new("An opponent's creature entering is silent too")
        .interaction(&[WARDEN])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[THRULL])
        .battlefield(P1, &[WARDEN, FOREST, FOREST])
        .hand(P1, &[BEARS])
        .actions(&[THEM.casts(BEARS), Resolve, stack(0), THEM.life(20)]),
    Scenario::new("Creature tokens entering together are silent")
        .interaction(&[WARDEN, names::RAISE_THE_ALARM])
        .battlefield(P0, &[THRULL, WARDEN, PLAINS, PLAINS])
        .hand(P0, &[names::RAISE_THE_ALARM])
        .actions(&[
            ME.casts(names::RAISE_THE_ALARM),
            Resolve,
            stack(0),
            ME.controls(SOLDIER, 2),
            ME.life(20),
        ]),
    Scenario::new("An ability about one or more creatures entering doesn't trigger")
        .interaction(&[names::VALLEY_QUESTCALLER, names::STORM_CROW])
        .battlefield(P0, &[THRULL, names::VALLEY_QUESTCALLER, ISLAND, ISLAND])
        .hand(P0, &[names::STORM_CROW])
        .actions(&[ME.casts(names::STORM_CROW), Resolve, stack(0)]),
    Scenario::new("A land that is no artifact or creature still triggers an ability")
        .interaction(&[COURSER])
        .battlefield(P0, &[THRULL, COURSER])
        .hand(P0, &[FOREST])
        .actions(&[ME.plays(FOREST), stack(1), Resolve, ME.life(21)]),
    Scenario::new("An artifact land entering is silent")
        .interaction(&[COURSER, CITADEL])
        .battlefield(P0, &[THRULL, COURSER])
        .hand(P0, &[CITADEL])
        .actions(&[ME.plays(CITADEL), stack(0), ME.life(20)]),
    // The permanent is read as it is on the battlefield, continuous effects included.
    Scenario::new("An enchantment that enters as a creature is silent")
        .interaction(&[WARDEN, OPALESCENCE, ANTHEM])
        .battlefield(P0, &[THRULL, WARDEN, OPALESCENCE, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[ANTHEM])
        .actions(&[ME.casts(ANTHEM), Resolve, stack(0), ME.life(20)]),
    // CR 603.6d: entering with counters is a static ability, which no event triggers.
    Scenario::new("A creature still enters with its counters")
        .interaction(&[BALLISTA])
        .battlefield(P0, &[THRULL, PLAINS, PLAINS])
        .hand(P0, &[BALLISTA])
        .actions(&[
            ME.casts(BALLISTA),
            ME.x(1),
            Resolve,
            ME.counters(BALLISTA, CounterKind::PlusOne, 1),
        ]),
    Scenario::new("A creature dying still triggers an ability")
        .interaction(&[names::DOOMED_TRAVELER, BOLT])
        .battlefield(P0, &[THRULL, names::DOOMED_TRAVELER, MOUNTAIN])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(names::DOOMED_TRAVELER),
            Resolve,
            stack(1),
            Resolve,
            ME.controls("Spirit Token", 1),
        ]),
];

/// The mana to cast the creature whose ability makes another block.
const FORESTS: &[&str] = &[FOREST, FOREST, FOREST, FOREST, FOREST];

/// "Target creature blocks this turn if able."
pub const BLOCKS_IF_ABLE: &[Scenario] = &[
    Scenario::new("The target must block the one attacker")
        .battlefield(P0, FORESTS)
        .permanents(P0, &[Permanent::new(BEARS)])
        .hand(P0, &[AMBUSHER])
        .battlefield(P1, &[SAMBAR])
        .actions(&[
            ME.casts(AMBUSHER),
            Resolve,
            ME.targets(SAMBAR),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            // Blocking is the one legal declaration, so the defending player is not asked: an
            // unscripted declaration would fail the scenario.
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(20),
            THEM.has(Zone::Graveyard, SAMBAR, 1),
        ]),
    Scenario::new("The target chooses which of two attackers it blocks")
        .battlefield(P0, FORESTS)
        .permanents(
            P0,
            &[Permanent::new(BEARS), Permanent::new(names::HILL_GIANT)],
        )
        .hand(P0, &[AMBUSHER])
        .battlefield(P1, &[SAMBAR])
        .actions(&[
            ME.casts(AMBUSHER),
            Resolve,
            ME.targets(SAMBAR),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.attacks_with(names::HILL_GIANT),
            THEM.deciding(DecisionKind::BlockTarget, 2),
            THEM.chooses(DecisionKind::BlockTarget, names::HILL_GIANT),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
        ]),
    // CR 509.1c: a tapped creature can obey no requirement to block, so none is asked of it.
    Scenario::new("A tapped target doesn't block")
        .battlefield(P0, FORESTS)
        .permanents(P0, &[Permanent::new(BEARS)])
        .hand(P0, &[AMBUSHER])
        .permanents(P1, &[Permanent::new(SAMBAR).tapped()])
        .actions(&[
            ME.casts(AMBUSHER),
            Resolve,
            ME.targets(SAMBAR),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
        ]),
    Scenario::new("Turned face up after attackers are declared, it makes a creature block")
        .battlefield(P0, &[FOREST; 8])
        .permanents(P0, &[Permanent::new(BEARS)])
        .hand(P0, &[AMBUSHER])
        .battlefield(P1, &[SAMBAR])
        .actions(&[
            ME.casts_face(AMBUSHER, FaceIx::DOWN_WARD),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            Action::TurnFaceUp {
                player: P0,
                card: AMBUSHER,
            },
            ME.targets(SAMBAR),
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(20),
            THEM.has(Zone::Graveyard, SAMBAR, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (TOMIK, TWO_ATTACK_YOU),
    (TOMIK, AFFINITY_FOR_PLANESWALKERS),
    (THRULL, SILENT_ENTRIES),
    (AMBUSHER, BLOCKS_IF_ABLE),
];
