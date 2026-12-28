//! "Choose one. If you control a commander as you cast this spell, you may choose both instead."
//! ([`vellum_card::ExtraModes`] over [`vellum_card::Filter::Commander`]), and a target that only a
//! spell whose optional behold cost was paid has ([`vellum_card::TargetSpec::if_paid`]).
//!
//! The modes are chosen as the spell is cast ([CR 700.2a]): "The controller of a modal spell or
//! activated ability chooses the mode(s) as part of casting that spell or activating that
//! ability." What becomes of the commander afterwards changes nothing.
//!
//! [CR 700.2a]: https://yawgatog.com/resources/magic-rules/#R7002a

use vellum_engine::card::{Castings, FaceIx, ManaColor};
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, GameFormat, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const AKROMA: &str = names::AKROMAS_WILL;
const JESKA: &str = names::JESKAS_WILL;
const NEXUS: &str = names::NEXUS_MENTALITY;
const HULK: &str = names::HULKS_THUNDERCLAP;
const GAMMA: &str = names::GAMMA_GROTESQUE;
const THREATEN: &str = names::THREATEN;
const BOLT: &str = names::LIGHTNING_BOLT;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;

/// Player 0's commander, a 2/1, and the commanders of players 1 (a 3/1 flier) and 2.
const MINE: &str = props::VANILLA.card;
const THEIRS: &str = props::FLIER.card;
const THIRDS: &str = props::GREEN_CREATURE.card;
/// A 3/3 with no abilities, which is nobody's commander.
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;
const EQUIPMENT: &str = props::EQUIPMENT.card;
const ARTIFACT: &str = props::ARTIFACT.card;

const THIRD: Player = Player(P2);

/// `player` chooses the mode printed at `index`, counted from 0.
const fn mode(player: Player, index: u64) -> Action {
    player.answers(DecisionKind::Mode, Pick::Number { n: index })
}

/// Player 0 attacks player 1 with the creature just declared.
const ATTACKS_THEM: Action = ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 });

/// A three-seat Commander game in player 0's first main phase, with every commander in its
/// owner's command zone.
const POD: Scenario = Scenario::new("pod")
    .seats(3)
    .format(GameFormat::Commander)
    .at(1, P0, TurnStep::PrecombatMain)
    .command_zone(P0, &[MINE])
    .command_zone(P1, &[THEIRS])
    .command_zone(P2, &[THIRDS])
    .library(P0, &[ISLAND; 6])
    .library(P1, &[PLAINS; 6])
    .library(P2, &[FOREST; 6]);

/// [`POD`] with player 0's commander on the battlefield, or wherever the scenario puts it.
const LED: Scenario = POD.command_zone(P0, &[]).commander(P0, MINE);

const AKROMAS: &[Scenario] = &[
    POD.titled("With its caster's commander in the command zone Akroma's Will has one mode")
        .battlefield(P0, &[WOLF, PLAINS, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[AKROMA])
        .actions(&[
            ME.casts(AKROMA),
            ME.deciding(DecisionKind::Mode, 2),
            mode(ME, 0),
            stack(1),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(WOLF),
            ATTACKS_THEM,
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(34),
            ME.life(40),
        ]),
    LED.titled("Akroma's Will with a commander gives double strike and lifelink together")
        .battlefield(P0, &[MINE, WOLF, PLAINS, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[AKROMA])
        .actions(&[
            ME.casts(AKROMA),
            mode(ME, 0),
            mode(ME, 1),
            stack(1),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(WOLF),
            ATTACKS_THEM,
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(34),
            ME.life(46),
            THIRD.life(40),
        ]),
];

const JESKAS: &[Scenario] = &[
    // "The commander you control doesn't have to be your commander."
    POD.titled("A stolen commander lets Jeska's Will do both and only the target's hand counts")
        .interaction(&[THREATEN])
        .command_zone(P1, &[])
        .commander(P1, THEIRS)
        .battlefield(P0, &[MOUNTAIN; 6])
        .battlefield(P1, &[THEIRS])
        .hand(P0, &[THREATEN, JESKA])
        .hand(P1, &[PLAINS, PLAINS, PLAINS])
        .hand(P2, &[FOREST, FOREST])
        .actions(&[
            ME.casts(THREATEN),
            Resolve,
            ME.controls(THEIRS, 1),
            ME.casts(JESKA),
            mode(ME, 0),
            mode(ME, 1),
            ME.targets_player(THIRD),
            Resolve,
            ME.mana(ManaColor::Red, 2),
            ME.has(Zone::Exile, ISLAND, 3),
            ME.plays(ISLAND),
            ME.controls(ISLAND, 1),
            ME.has(Zone::Exile, ISLAND, 2),
        ]),
    // "Once you've chosen both modes for the spell, it doesn't matter whether you continue to
    // control a commander."
    LED.titled("Jeska's Will keeps both modes when the commander dies in response")
        .interaction(&[BOLT])
        .battlefield(P0, &[MINE, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P0, &[JESKA])
        .hand(P1, &[BOLT, PLAINS, PLAINS])
        .actions(&[
            ME.casts(JESKA),
            mode(ME, 0),
            mode(ME, 1),
            ME.targets_player(THEM),
            THEM.casts(BOLT),
            THEM.targets(MINE),
            Resolve,
            ME.yes(),
            ME.has(Zone::Command, MINE, 1),
            Resolve,
            ME.mana(ManaColor::Red, 2),
            ME.has(Zone::Exile, ISLAND, 3),
        ]),
    // The second seat casts it, and its own commander is the one that counts.
    POD.titled("Jeska's Will in the second seat reads that seat's commander")
        .at(2, P1, TurnStep::PrecombatMain)
        .command_zone(P1, &[])
        .commander(P1, THEIRS)
        .battlefield(P1, &[THEIRS, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P1, &[JESKA])
        .hand(P0, &[ISLAND])
        .actions(&[
            THEM.casts(JESKA),
            mode(THEM, 0),
            mode(THEM, 1),
            THEM.targets_player(ME),
            Resolve,
            THEM.mana(ManaColor::Red, 1),
            THEM.has(Zone::Exile, PLAINS, 3),
        ]),
];

/// Player 0's commander with two +1/+1 counters, a 3/3 with one, and four Islands.
const COUNTED: Scenario = LED
    .permanents(
        P0,
        &[
            Permanent::new(MINE).counters(CounterKind::PlusOne, 2),
            Permanent::new(WOLF).counters(CounterKind::PlusOne, 1),
            Permanent::new(EQUIPMENT),
        ],
    )
    .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
    .hand(P0, &[NEXUS]);

const NEXUSES: &[Scenario] = &[
    COUNTED
        .titled("Nexus Mentality moves the counters first and then draws for all of them")
        .actions(&[
            ME.casts(NEXUS),
            mode(ME, 0),
            mode(ME, 1),
            ME.targets(MINE),
            ME.targets(WOLF),
            ME.targets(WOLF),
            Resolve,
            ME.counters(MINE, CounterKind::PlusOne, 0),
            ME.counters(WOLF, CounterKind::PlusOne, 0),
            ME.has_cards(Zone::Hand, 3),
        ]),
    COUNTED
        .titled("Nexus Mentality draws nothing for a permanent whose counters it moved away")
        .actions(&[
            ME.casts(NEXUS),
            mode(ME, 0),
            mode(ME, 1),
            ME.targets(MINE),
            ME.targets(WOLF),
            ME.targets(MINE),
            Resolve,
            ME.counters(WOLF, CounterKind::PlusOne, 3),
            ME.has_cards(Zone::Hand, 0),
        ]),
    COUNTED
        .titled("Nexus Mentality draws nothing for a target that left after moving other counters")
        .interaction(&[BOLT])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BOLT])
        .permanents(
            P0,
            &[
                Permanent::new(MINE).counters(CounterKind::PlusOne, 1),
                Permanent::new(WOLF).counters(CounterKind::PlusOne, 2),
                Permanent::new(EQUIPMENT),
            ],
        )
        .actions(&[
            ME.casts(NEXUS),
            mode(ME, 0),
            mode(ME, 1),
            ME.targets(WOLF),
            ME.targets(EQUIPMENT),
            ME.targets(MINE),
            THEM.casts(BOLT),
            THEM.targets(MINE),
            Resolve,
            ME.yes(),
            Resolve,
            ME.counters(EQUIPMENT, CounterKind::PlusOne, 2),
            ME.has_cards(Zone::Hand, 0),
        ]),
    // "Another target nonland permanent you control" has no legal choice, so only the second mode
    // does.
    LED.titled("With one nonland permanent a commander's controller still has one mode")
        .permanents(
            P0,
            &[Permanent::new(MINE).counters(CounterKind::PlusOne, 2)],
        )
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[NEXUS])
        .actions(&[
            ME.casts(NEXUS),
            stack(1),
            Resolve,
            ME.counters(MINE, CounterKind::PlusOne, 0),
            ME.has_cards(Zone::Hand, 2),
        ]),
];

/// Player 0 casts Hulk's Thunderclap and beholds a Gamma creature.
const BEHOLDS: Action = Action::Cast {
    player: P0,
    card: HULK,
    face: FaceIx::FRONT,
    costs: Castings::only(0),
};

/// Hulk's Thunderclap with a 3/3 to deal the damage, and a 3/1 flier and two artifacts on the other
/// side.
const CLAP: Scenario = Scenario::setup()
    .at(1, P0, TurnStep::PrecombatMain)
    .interaction(&[GAMMA])
    .battlefield(P0, &[GAMMA, WOLF, FOREST, FOREST])
    .battlefield(P1, &[THEIRS, EQUIPMENT, ARTIFACT])
    .hand(P0, &[HULK]);

const THUNDERCLAPS: &[Scenario] = &[
    CLAP.titled("Hulk's Thunderclap beholds a permanent and destroys an artifact")
        .actions(&[
            BEHOLDS,
            ME.targets(WOLF),
            ME.targets(THEIRS),
            ME.targets(EQUIPMENT),
            Resolve,
            THEM.has(Zone::Graveyard, THEIRS, 1),
            THEM.has(Zone::Graveyard, EQUIPMENT, 1),
            THEM.controls(ARTIFACT, 1),
            ME.controls(GAMMA, 1),
        ]),
    CLAP.titled("Hulk's Thunderclap beholds a Gamma creature card, which stays in hand")
        .battlefield(P0, &[MINE, WOLF, FOREST, FOREST])
        .hand(P0, &[HULK, GAMMA])
        .actions(&[
            BEHOLDS,
            ME.targets(WOLF),
            ME.targets(THEIRS),
            ME.targets(ARTIFACT),
            Resolve,
            ME.has(Zone::Hand, GAMMA, 1),
            THEM.has(Zone::Graveyard, THEIRS, 1),
            THEM.has(Zone::Graveyard, ARTIFACT, 1),
            THEM.controls(EQUIPMENT, 1),
        ]),
    CLAP.titled("Hulk's Thunderclap that beheld nothing has no artifact to target")
        .actions(&[
            ME.casts(HULK),
            ME.targets(WOLF),
            ME.targets(THEIRS),
            stack(1),
            Resolve,
            THEM.has(Zone::Graveyard, THEIRS, 1),
            THEM.controls(EQUIPMENT, 1),
            THEM.controls(ARTIFACT, 1),
        ]),
    // The creature that would deal the damage is gone, so there is no damage, and the instruction
    // about the artifact is still followed (see CR 608.2b).
    CLAP.titled("Hulk's Thunderclap destroys its artifact after the beheld creature left")
        .interaction(&[GAMMA, BOLT])
        .battlefield(P1, &[THEIRS, EQUIPMENT, ARTIFACT, MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            BEHOLDS,
            ME.targets(GAMMA),
            ME.targets(THEIRS),
            ME.targets(EQUIPMENT),
            THEM.casts(BOLT),
            THEM.targets(GAMMA),
            // Nobody can answer the spell once the Lightning Bolt is gone, so it resolves too.
            Resolve,
            ME.has(Zone::Graveyard, GAMMA, 1),
            THEM.controls(THEIRS, 1),
            THEM.has(Zone::Graveyard, EQUIPMENT, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as that
/// card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (AKROMA, AKROMAS),
    (JESKA, JESKAS),
    (NEXUS, NEXUSES),
    (HULK, THUNDERCLAPS),
];
