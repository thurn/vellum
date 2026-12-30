//! Cards that several abilities exile or return, each found by the one ability linked to it
//! ([CR 607.2a]): the cards one of two permanents exiled, the card one of two tokens was created
//! for, and the creature an enchantment put onto the battlefield. Each also with a permanent that
//! left before its ability resolved, or that another player took control of.
//!
//! [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a

use vellum_card::{Castings, FaceIx};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const STEAMBOAT: &str = names::FOREBODING_STEAMBOAT;
const FORAGERS: &str = names::BRONZEBEAK_FORAGERS;
const TIMOTHAR: &str = names::TIMOTHAR_BARON_OF_BATS;
const NECROMANCY: &str = names::NECROMANCY;
const ZARA: &str = names::ZARA_RENEGADE_RECRUITER;

/// A Vampire with "Sacrifice this creature: Remove all counters from target permanent."
const HEXMAGE: &str = names::VAMPIRE_HEXMAGE;
const PROCESSION: &str = names::ANOINTED_PROCESSION;
/// Protection from black.
const KNIGHT: &str = names::WHITE_KNIGHT;
const SOWER: &str = names::SOWER_OF_TEMPTATION;
const NATURALIZE: &str = names::NATURALIZE;
const SWORDS: &str = names::SWORDS_TO_PLOWSHARES;
const BEARS: &str = props::GREEN_CREATURE.card;
const SAMBAR: &str = props::VANILLA.card;
const GEIST: &str = props::FLIER.card;
const WALKER: &str = props::PLANESWALKER.card;
const SWAMP: &str = names::SWAMP;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;
const FOREST: &str = names::FOREST;
const BAT: &str = "Bat Token";
const CLUE: &str = "Clue Token";

const THIRD: Player = Player(P2);

const DECK: &[&str] = &[ISLAND; 4];

/// The Steamboat with its cost, and a Naturalize for the player who owns none of the choices.
const BOATING: Scenario = Scenario::setup()
    .hand(P0, &[STEAMBOAT])
    .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, BEARS])
    .hand(P1, &[NATURALIZE])
    .library(P0, DECK)
    .library(P1, DECK);

/// "Each player chooses two nontoken, non-Vehicle creatures they control. Exile them until this
/// Vehicle leaves the battlefield."
const STEAMBOATS: &[Scenario] = &[
    BOATING
        .titled("Each player's two creatures are exiled and return as the Vehicle leaves")
        .interaction(&[NATURALIZE, HEXMAGE])
        .battlefield(P1, &[SAMBAR, GEIST, HEXMAGE, FOREST, FOREST])
        .actions(&[
            ME.casts(STEAMBOAT),
            Resolve,
            Resolve,
            THEM.picks(SAMBAR),
            THEM.picks(GEIST),
            ME.controls(BEARS, 0),
            THEM.controls(SAMBAR, 0),
            THEM.controls(GEIST, 0),
            THEM.controls(HEXMAGE, 1),
            THEM.casts(NATURALIZE),
            Resolve,
            ME.controls(BEARS, 1),
            THEM.controls(SAMBAR, 1),
            THEM.controls(GEIST, 1),
        ]),
    BOATING
        .titled("A Vehicle destroyed before its ability resolves exiles nothing")
        .interaction(&[NATURALIZE])
        .battlefield(P1, &[SAMBAR, GEIST, FOREST, FOREST])
        .actions(&[
            ME.casts(STEAMBOAT),
            Resolve,
            ME.passes(),
            THEM.casts(NATURALIZE),
            Resolve,
            Resolve,
            ME.controls(BEARS, 1),
            THEM.controls(SAMBAR, 1),
            THEM.controls(GEIST, 1),
        ]),
    Scenario::new("A card put into the graveyard as the Vehicle attacks stays there")
        .interaction(&[HEXMAGE, SWORDS])
        .at(1, P0, TurnStep::PostcombatMain)
        .hand(P0, &[STEAMBOAT, SWORDS])
        .battlefield(
            P0,
            &[
                SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, PLAINS, BEARS, SAMBAR, HEXMAGE,
            ],
        )
        .library(P0, DECK)
        .library(P1, DECK)
        .actions(&[
            ME.casts(STEAMBOAT),
            Resolve,
            Resolve,
            ME.picks(BEARS),
            ME.picks(SAMBAR),
            advance_to(3, TurnStep::PrecombatMain),
            ME.activates(STEAMBOAT, 2),
            Resolve,
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(STEAMBOAT),
            Resolve,
            ME.picks(SAMBAR),
            ME.has(Zone::Graveyard, SAMBAR, 1),
            ME.controls(CLUE, 1),
            ME.casts(SWORDS),
            ME.targets(STEAMBOAT),
            Resolve,
            ME.controls(BEARS, 1),
            ME.has(Zone::Graveyard, SAMBAR, 1),
        ]),
];

/// "{X}{W}: Put target card with mana value X exiled with this creature into its owner's
/// graveyard. You gain X life."
const FORAGED: &[Scenario] =
    &[
        Scenario::new("A card put into the graveyard is not returned with the others")
            .seats(3)
            .interaction(&[SWORDS])
            .hand(P0, &[FORAGERS, SWORDS])
            .battlefield(P0, &[PLAINS; 8])
            .battlefield(P1, &[BEARS])
            .battlefield(P2, &[GEIST])
            .actions(&[
                ME.casts(FORAGERS),
                Resolve,
                ME.target_count(2),
                ME.targets(BEARS),
                Resolve,
                stack(0),
                THEM.controls(BEARS, 0),
                THIRD.controls(GEIST, 0),
                THEM.has(Zone::Exile, BEARS, 1),
                THIRD.has(Zone::Exile, GEIST, 1),
                ME.activates(FORAGERS, 1),
                ME.x(2),
                Resolve,
                THEM.has(Zone::Graveyard, BEARS, 1),
                ME.life(22),
                ME.casts(SWORDS),
                ME.has(Zone::Exile, FORAGERS, 1),
                THIRD.controls(GEIST, 1),
                THEM.controls(BEARS, 0),
            ]),
    ];

/// "Whenever another nontoken Vampire you control dies, you may pay {1} and exile it. If you do,
/// create a 1/1 black Bat creature token with flying. It gains "When this token deals combat damage
/// to a player, sacrifice it and return the exiled card to the battlefield tapped.""
const BATS: &[Scenario] = &[
    Scenario::new("Each of two Bats returns only the card it was created for")
        .at(1, P0, TurnStep::PostcombatMain)
        .interaction(&[HEXMAGE])
        .battlefield(P0, &[TIMOTHAR, HEXMAGE, HEXMAGE, SWAMP])
        .library(P0, DECK)
        .library(P1, DECK)
        .actions(&[
            ME.activates(HEXMAGE, 0),
            ME.targets(TIMOTHAR),
            Resolve,
            ME.yes(),
            ME.controls(BAT, 1),
            ME.has(Zone::Exile, HEXMAGE, 1),
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            ME.activates(HEXMAGE, 0),
            ME.targets(TIMOTHAR),
            Resolve,
            ME.yes(),
            Resolve,
            ME.controls(BAT, 2),
            ME.has(Zone::Exile, HEXMAGE, 2),
            ME.passes(),
            ME.attacks_with(BAT),
            ME.done_attacking(),
            advance_to(3, TurnStep::CombatDamage),
            Resolve,
            THEM.life(19),
            ME.controls(BAT, 1),
            ME.tapped(HEXMAGE, 1),
            ME.has(Zone::Exile, HEXMAGE, 1),
        ]),
    Scenario::new("Two Bats created together return their one card once")
        .at(1, P0, TurnStep::PostcombatMain)
        .interaction(&[HEXMAGE, PROCESSION])
        .battlefield(P0, &[TIMOTHAR, HEXMAGE, PROCESSION, SWAMP])
        .library(P0, DECK)
        .library(P1, DECK)
        .actions(&[
            ME.activates(HEXMAGE, 0),
            ME.targets(TIMOTHAR),
            Resolve,
            ME.yes(),
            ME.controls(BAT, 2),
            Resolve,
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BAT),
            ME.attacks_with(BAT),
            ME.done_attacking(),
            ME.chooses(DecisionKind::TriggerOrder, BAT),
            stack(2),
            Resolve,
            ME.controls(BAT, 1),
            ME.controls(HEXMAGE, 1),
            Resolve,
            ME.controls(BAT, 0),
            ME.controls(HEXMAGE, 1),
        ]),
    Scenario::new("A stolen Bat returns the card under its new controller's control")
        .at(1, P0, TurnStep::PostcombatMain)
        .interaction(&[HEXMAGE, SOWER])
        .battlefield(P0, &[TIMOTHAR, HEXMAGE, SWAMP])
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P1, &[SOWER])
        .library(P0, DECK)
        .library(P1, DECK)
        .actions(&[
            ME.activates(HEXMAGE, 0),
            ME.targets(TIMOTHAR),
            Resolve,
            ME.yes(),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(SOWER),
            Resolve,
            THEM.targets(BAT),
            Resolve,
            THEM.controls(BAT, 1),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(4, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(BAT),
            THEM.done_attacking(),
            advance_to(4, TurnStep::CombatDamage),
            Resolve,
            THEM.controls(BAT, 0),
            THEM.tapped(HEXMAGE, 1),
            ME.has(Zone::Exile, HEXMAGE, 0),
        ]),
    Scenario::new("A Vampire whose controller doesn't pay stays in the graveyard")
        .interaction(&[HEXMAGE])
        .battlefield(P0, &[TIMOTHAR, HEXMAGE, SWAMP])
        .actions(&[
            ME.activates(HEXMAGE, 0),
            ME.targets(TIMOTHAR),
            Resolve,
            ME.no(),
            ME.controls(BAT, 0),
            ME.has(Zone::Graveyard, HEXMAGE, 1),
        ]),
];

/// Casts Necromancy when a sorcery couldn't be cast, as its own text allows.
const FLASHED: Action = Action::Cast {
    player: P0,
    card: NECROMANCY,
    face: FaceIx::FRONT,
    costs: Castings::only(0),
};

/// "When this enchantment leaves the battlefield, that creature's controller sacrifices it."
const NECROMANCIES: &[Scenario] = &[
    Scenario::new("The creature's new controller sacrifices it as the Aura leaves")
        .interaction(&[SOWER, NATURALIZE])
        .hand(P0, &[NECROMANCY])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
        .graveyard(P1, &[BEARS])
        .hand(P1, &[SOWER, NATURALIZE])
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND, ISLAND, FOREST, FOREST])
        .library(P0, DECK)
        .library(P1, DECK)
        .actions(&[
            ME.casts(NECROMANCY),
            Resolve,
            Resolve,
            ME.controls(BEARS, 1),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(SOWER),
            Resolve,
            THEM.targets(BEARS),
            Resolve,
            THEM.controls(BEARS, 1),
            ME.controls(NECROMANCY, 1),
            THEM.casts(NATURALIZE),
            Resolve,
            Resolve,
            THEM.controls(BEARS, 0),
            THEM.has(Zone::Graveyard, BEARS, 1),
        ]),
    Scenario::new("An enchantment destroyed before it becomes an Aura returns nothing")
        .interaction(&[NATURALIZE])
        .hand(P0, &[NECROMANCY])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
        .graveyard(P0, &[BEARS])
        .hand(P1, &[NATURALIZE])
        .battlefield(P1, &[FOREST, FOREST])
        .actions(&[
            ME.casts(NECROMANCY),
            Resolve,
            ME.passes(),
            THEM.casts(NATURALIZE),
            Resolve,
            stack(0),
            ME.controls(BEARS, 0),
            ME.has(Zone::Graveyard, BEARS, 1),
        ]),
    Scenario::new("A creature the Aura can't enchant is sacrificed as the Aura goes")
        .interaction(&[KNIGHT])
        .hand(P0, &[NECROMANCY])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
        .graveyard(P0, &[KNIGHT])
        .actions(&[
            ME.casts(NECROMANCY),
            Resolve,
            ME.controls(NECROMANCY, 1),
            Resolve,
            ME.controls(KNIGHT, 1),
            ME.has(Zone::Graveyard, NECROMANCY, 1),
            stack(1),
            Resolve,
            ME.has(Zone::Graveyard, KNIGHT, 1),
        ]),
    Scenario::new("An Aura cast at instant speed goes in the cleanup step with its creature")
        .at(2, P1, TurnStep::BeginningOfCombat)
        .hand(P0, &[NECROMANCY])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
        .graveyard(P0, &[BEARS])
        .library(P0, DECK)
        .library(P1, DECK)
        .actions(&[
            FLASHED,
            Resolve,
            ME.controls(BEARS, 1),
            advance_to(2, TurnStep::Cleanup),
            Resolve,
            ME.has(Zone::Graveyard, NECROMANCY, 1),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
        ]),
];

/// "Look at defending player's hand. You may put a creature card from it onto the battlefield under
/// your control tapped and attacking that player or a planeswalker they control. Return that
/// creature to its owner's hand at the beginning of the next end step."
const RECRUITS: &[Scenario] = &[
    Scenario::new("A creature recruited to attack a planeswalker returns to its owner's hand")
        .battlefield(P0, &[ZARA])
        .permanents(P1, &[Permanent::new(WALKER)])
        .hand(P1, &[BEARS, ISLAND])
        .library(P0, DECK)
        .library(P1, DECK)
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ZARA),
            ME.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
            Resolve,
            ME.yes(),
            ME.chooses(DecisionKind::AttackTarget, WALKER),
            advance_to(1, TurnStep::PostcombatMain),
            ME.tapped(BEARS, 1),
            THEM.has_loyalty(WALKER, 1),
            THEM.life(16),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.controls(BEARS, 0),
            THEM.has(Zone::Hand, BEARS, 1),
        ]),
    Scenario::new("Only the hand of the player Zara attacks is looked at, and none need be chosen")
        .seats(3)
        .battlefield(P0, &[ZARA])
        .hand(P1, &[BEARS])
        .hand(P2, &[SAMBAR])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ZARA),
            ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P2 }),
            Resolve,
            ME.no(),
            THIRD.has(Zone::Hand, SAMBAR, 1),
            THEM.has(Zone::Hand, BEARS, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (STEAMBOAT, STEAMBOATS),
    (FORAGERS, FORAGED),
    (TIMOTHAR, BATS),
    (NECROMANCY, NECROMANCIES),
    (ZARA, RECRUITS),
];
