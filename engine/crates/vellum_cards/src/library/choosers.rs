//! A mode that an opponent chooses ([`vellum_card::Ability::opponent_chooses_mode`]), a creature that
//! each player pays for or sacrifices ([`vellum_card::ChoiceEffect::PayItsManaCostOrSacrifice`]), and
//! a ban on the player who controls the most permanents
//! ([`vellum_card::Players::ControllingMostPermanents`]) that a sacrifice lets them ignore
//! ([`vellum_card::Ability::sacrifice_to_ignore`]).

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use crate::names;

const LAT_NAM: &str = names::LIBRARY_OF_LAT_NAM;
const TARIFF: &str = names::TARIFF;
const ENGINE: &str = names::DAMPING_ENGINE;

const BEARS: &str = names::GRIZZLY_BEARS;
const GIANT: &str = names::HILL_GIANT;
const THOPTER: &str = names::ORNITHOPTER;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;
const FOREST: &str = names::FOREST;

const LEFT: Player = Player(P1);
const RIGHT: Player = Player(P2);

const fn mode(chooser: Player, n: u64) -> Action {
    chooser.answers(DecisionKind::Mode, Pick::Number { n })
}

const STUDIES: Scenario = Scenario::setup()
    .battlefield(P0, &[ISLAND; 7])
    .library(P0, &[PLAINS, PLAINS, PLAINS, FOREST])
    .library(P1, &[ISLAND; 4])
    .hand(P0, &[LAT_NAM]);

const MODE_BY_OPPONENT: &[Scenario] = &[
    STUDIES
        .titled("The opponent has Library of Lat-Nam draw three cards at the next turn's upkeep")
        .actions(&[
            ME.casts(LAT_NAM),
            THEM.deciding(DecisionKind::Mode, 2),
            mode(THEM, 0),
            Resolve,
            ME.has_cards(Zone::Hand, 0),
            advance_to(2, TurnStep::Draw),
            ME.has(Zone::Hand, PLAINS, 3),
        ]),
    STUDIES
        .titled("The opponent has Library of Lat-Nam search, and its caster takes the card")
        .actions(&[
            ME.casts(LAT_NAM),
            mode(THEM, 1),
            Resolve,
            ME.picks(FOREST),
            ME.has(Zone::Hand, FOREST, 1),
            advance_to(2, TurnStep::Draw),
            ME.has_cards(Zone::Hand, 1),
        ]),
    STUDIES
        .titled("An opponent's copy of Library of Lat-Nam keeps the mode, for its own controller")
        .interaction(&[names::TWINCAST])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[names::TWINCAST])
        .library(P1, &[FOREST; 8])
        .actions(&[
            ME.casts(LAT_NAM),
            mode(THEM, 0),
            THEM.casts(names::TWINCAST),
            Resolve,
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            ME.has(Zone::Hand, PLAINS, 3),
            // Three from the copy and one from the draw step.
            THEM.has(Zone::Hand, FOREST, 4),
        ]),
    STUDIES
        .titled("With two opponents the caster of Library of Lat-Nam says which one chooses")
        .seats(3)
        .library(P2, &[ISLAND; 4])
        .actions(&[
            ME.casts(LAT_NAM),
            ME.chooses_player(RIGHT),
            mode(RIGHT, 0),
            Resolve,
            advance_to(2, TurnStep::Draw),
            ME.has(Zone::Hand, PLAINS, 3),
        ]),
    STUDIES
        .titled("Another opponent chooses the mode when the one asked has left the game")
        .seats(3)
        .library(P2, &[ISLAND; 4])
        .actions(&[
            ME.casts(LAT_NAM),
            ME.chooses_player(RIGHT),
            Action::Concede { player: P2 },
            mode(LEFT, 0),
            Resolve,
            advance_to(2, TurnStep::Draw),
            ME.has(Zone::Hand, PLAINS, 3),
        ]),
];

const DUTY: Scenario = Scenario::setup()
    .battlefield(P0, &[PLAINS, PLAINS])
    .hand(P0, &[TARIFF]);

const PAID_FOR: &[Scenario] = &[
    DUTY.titled(
        "Tariff takes a player's most expensive creature and spares the other they paid for",
    )
    .battlefield(P0, &[PLAINS, PLAINS, BEARS])
    .battlefield(
        P1,
        &[
            GIANT,
            BEARS,
            names::MOUNTAIN,
            names::MOUNTAIN,
            names::MOUNTAIN,
            names::MOUNTAIN,
        ],
    )
    .actions(&[
        ME.casts(TARIFF),
        Resolve,
        THEM.yes(),
        THEM.controls(GIANT, 1),
        THEM.controls(BEARS, 1),
        ME.has(Zone::Graveyard, BEARS, 1),
    ]),
    DUTY.titled("Tariff asks for the colors of the creature's cost")
        .battlefield(P1, &[GIANT, FOREST, FOREST, FOREST, FOREST])
        .actions(&[
            ME.casts(TARIFF),
            Resolve,
            THEM.has(Zone::Graveyard, GIANT, 1),
        ]),
    DUTY.titled("A player declines Tariff and sacrifices the creature they chose of those tied")
        .battlefield(P1, &[BEARS, names::RUNECLAW_BEAR, FOREST, FOREST])
        .actions(&[
            ME.casts(TARIFF),
            Resolve,
            THEM.picks(names::RUNECLAW_BEAR),
            THEM.no(),
            THEM.has(Zone::Graveyard, names::RUNECLAW_BEAR, 1),
            THEM.controls(BEARS, 1),
        ]),
    DUTY.titled("A creature that costs {0} can be paid for, and one that costs {X} costs {0}")
        .interaction(&[names::ENDLESS_ONE])
        .battlefield(P0, &[PLAINS, PLAINS, THOPTER])
        .permanents(
            P1,
            &[Permanent::new(names::ENDLESS_ONE).counters(vellum_card::CounterKind::PlusOne, 2)],
        )
        .actions(&[
            ME.casts(TARIFF),
            Resolve,
            ME.yes(),
            THEM.yes(),
            ME.controls(THOPTER, 1),
            THEM.controls(names::ENDLESS_ONE, 1),
        ]),
    DUTY.titled("Nobody can pay for a token or a face-down creature, which have no mana cost")
        .interaction(&[names::RAISE_THE_ALARM, names::WILLBENDER])
        .hand(P0, &[TARIFF, names::RAISE_THE_ALARM])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS])
        .permanents(P0, &[Permanent::token("Soldier Token")])
        .battlefield(P1, &[ISLAND, ISLAND])
        .permanents(P1, &[Permanent::new(names::WILLBENDER).face_down()])
        .actions(&[
            ME.casts(TARIFF),
            Resolve,
            ME.controls("Soldier Token", 0),
            THEM.has(Zone::Graveyard, names::WILLBENDER, 1),
        ]),
    DUTY.titled("A creature sacrificed for the mana that pays for it isn't sacrificed again")
        .interaction(&[names::BLOOD_PET])
        .battlefield(P1, &[names::BLOOD_PET])
        .actions(&[
            ME.casts(TARIFF),
            Resolve,
            THEM.yes(),
            THEM.has(Zone::Graveyard, names::BLOOD_PET, 1),
        ]),
    DUTY.titled("Each of three players answers Tariff in turn order for their own creature")
        .seats(3)
        .battlefield(P0, &[PLAINS, PLAINS, THOPTER])
        .battlefield(P1, &[BEARS, FOREST, FOREST])
        .battlefield(P2, &[BEARS, FOREST, FOREST])
        .actions(&[
            ME.casts(TARIFF),
            Resolve,
            ME.no(),
            LEFT.yes(),
            RIGHT.no(),
            ME.has(Zone::Graveyard, THOPTER, 1),
            LEFT.controls(BEARS, 1),
            RIGHT.has(Zone::Graveyard, BEARS, 1),
        ]),
];

const LEADS: Scenario = Scenario::setup()
    .battlefield(P0, &[ENGINE, PLAINS, PLAINS])
    .battlefield(P1, &[FOREST, FOREST])
    .hand(P0, &[THOPTER, PLAINS]);

const MOST_PERMANENTS: &[Scenario] = &[
    LEADS
        .titled("The controller of Damping Engine sacrifices a land to cast and play a land")
        .actions(&[
            ME.can_activate(ENGINE, true),
            ME.activates(ENGINE, 2),
            ME.picks(PLAINS),
            ME.casts(THOPTER),
            Resolve,
            // They control the most again, and still ignore it.
            ME.plays(PLAINS),
            ME.controls(PLAINS, 2),
            ME.controls(THOPTER, 1),
        ]),
    LEADS
        .titled("A player tied for the most permanents is free of Damping Engine")
        .battlefield(P1, &[FOREST, FOREST, FOREST])
        .actions(&[
            ME.can_activate(ENGINE, false),
            ME.casts(THOPTER),
            Resolve,
            ME.controls(THOPTER, 1),
        ]),
    LEADS
        .titled("Damping Engine may be sacrificed to ignore itself")
        .actions(&[
            ME.activates(ENGINE, 2),
            ME.picks(ENGINE),
            ME.has(Zone::Graveyard, ENGINE, 1),
            ME.casts(THOPTER),
            Resolve,
            ME.controls(THOPTER, 1),
        ]),
    LEADS
        .titled("A ban on sacrifices for abilities doesn't stop the one for Damping Engine")
        .interaction(&[names::YASHARN_IMPLACABLE_EARTH])
        .battlefield(P1, &[names::YASHARN_IMPLACABLE_EARTH])
        .actions(&[
            ME.activates(ENGINE, 2),
            ME.picks(ENGINE),
            ME.has(Zone::Graveyard, ENGINE, 1),
        ]),
    LEADS
        .titled("An opponent with the most permanents pays with their own on their turn")
        .battlefield(P1, &[FOREST, FOREST, FOREST, FOREST, FOREST])
        .hand(P1, &[THOPTER])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            THEM.activates(ENGINE, 2),
            THEM.has(Zone::Graveyard, FOREST, 1),
            THEM.casts(THOPTER),
            Resolve,
            THEM.controls(THOPTER, 1),
        ]),
];

/// This module's scenarios by the card that has the ability, which the oracles play as that
/// card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (LAT_NAM, MODE_BY_OPPONENT),
    (TARIFF, PAID_FOR),
    (ENGINE, MOST_PERMANENTS),
];
