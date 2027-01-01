//! Madness that a permanent gives the Vampire creature cards its controller owns, and madness costs
//! with {X} ([CR 702.35a]).
//!
//! [CR 702.35a]: https://yawgatog.com/resources/magic-rules/#R70235a

use vellum_card::{Castings, DecisionKind, FaceIx, TurnStep, Zone};
use vellum_scenario::{GameFormat, P0, P1, P2, Scenario};
use vellum_scenario_types::{ME, Pick, Player, Resolve, THEM, advance_to};

use crate::{names, props};

const GORGER: &str = names::FALKENRATH_GORGER;
const THRILL: &str = names::THRILL_OF_POSSIBILITY;
const TREASON: &str = names::ACT_OF_TREASON;
const BOLT: &str = names::LIGHTNING_BOLT;
/// {2}{B}, with no abilities.
const NOBLE: &str = names::VAMPIRE_NOBLE;
/// {2}{R}, "Madness {1}{R}".
const BLOODMAD: &str = names::BLOODMAD_VAMPIRE;
const BEARS: &str = props::GREEN_CREATURE.card;
const MOUNTAIN: &str = names::MOUNTAIN;
const SWAMP: &str = names::SWAMP;
const ISLAND: &str = names::ISLAND;
const FLOORBOARDS: &str = names::FROM_UNDER_THE_FLOORBOARDS;
const FOLD: &str = names::WELCOME_TO_THE_FOLD;
/// 3/3.
const CENTAUR: &str = names::CENTAUR_COURSER;
/// {B}, a Vampire creature; its back face, Lisette, Dean of the Root, costs {2}{G}{G}.
const VALENTIN: &str = names::VALENTIN_DEAN_OF_THE_VEIN;
const LISETTE: &str = "Lisette, Dean of the Root";

const DRAWS: &[&str] = &[names::FOREST, names::ISLAND];

pub const GIVEN: &[Scenario] = &[
    Scenario::new("A Vampire discarded with Falkenrath Gorger out is cast for its mana cost")
        .interaction(&[THRILL, NOBLE])
        .hand(P0, &[THRILL, NOBLE])
        .battlefield(P0, &[GORGER, MOUNTAIN, MOUNTAIN, SWAMP, SWAMP, SWAMP])
        .library(P0, DRAWS)
        .actions(&[
            ME.casts(THRILL),
            ME.yes(),
            Resolve,
            ME.controls(NOBLE, 1),
            ME.tapped(SWAMP, 3),
            Resolve,
            ME.has_cards(Zone::Hand, 2),
            ME.has(Zone::Exile, NOBLE, 0),
        ]),
    Scenario::new("Declining a given madness puts the Vampire into the graveyard")
        .interaction(&[THRILL, NOBLE])
        .hand(P0, &[THRILL, NOBLE])
        .battlefield(P0, &[GORGER, MOUNTAIN, MOUNTAIN, SWAMP, SWAMP, SWAMP])
        .library(P0, DRAWS)
        .actions(&[
            ME.casts(THRILL),
            ME.no(),
            Resolve,
            ME.has(Zone::Graveyard, NOBLE, 1),
            ME.has_cards(Zone::Hand, 2),
        ]),
    Scenario::new("Falkenrath Gorger gives a discarded creature that is no Vampire nothing")
        .interaction(&[THRILL])
        .hand(P0, &[THRILL, BEARS])
        .battlefield(
            P0,
            &[GORGER, MOUNTAIN, MOUNTAIN, names::FOREST, names::FOREST],
        )
        .library(P0, DRAWS)
        .actions(&[
            ME.casts(THRILL),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.has_cards(Zone::Hand, 2),
        ]),
    Scenario::new("Falkenrath Gorger gives itself no madness as it is discarded")
        .interaction(&[THRILL])
        .hand(P0, &[THRILL, GORGER])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .library(P0, DRAWS)
        .actions(&[
            ME.casts(THRILL),
            Resolve,
            ME.has(Zone::Graveyard, GORGER, 1),
            ME.has_cards(Zone::Hand, 2),
        ]),
    Scenario::new("A Vampire given madness is still cast after Falkenrath Gorger has died")
        .interaction(&[names::MIND_ROT, NOBLE, BOLT])
        .at(2, P1, TurnStep::PrecombatMain)
        .hand(P0, &[NOBLE])
        .battlefield(P0, &[GORGER, SWAMP, SWAMP, SWAMP])
        .hand(P1, &[names::MIND_ROT, BOLT])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP, MOUNTAIN])
        .actions(&[
            THEM.casts(names::MIND_ROT),
            THEM.targets_player(ME),
            Resolve,
            THEM.casts(BOLT),
            THEM.targets(GORGER),
            Resolve,
            ME.has(Zone::Graveyard, GORGER, 1),
            Resolve,
            ME.yes(),
            Resolve,
            ME.controls(NOBLE, 1),
        ]),
    Scenario::new("A discarded Vampire with two madness costs is cast for the one it prints")
        .interaction(&[THRILL, BLOODMAD])
        .hand(P0, &[THRILL, BLOODMAD])
        .battlefield(
            P0,
            &[GORGER, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .library(P0, DRAWS)
        .actions(&[
            ME.casts(THRILL),
            ME.deciding(DecisionKind::ChooseObject, 2),
            ME.picks(BLOODMAD),
            ME.yes(),
            Resolve,
            ME.controls(BLOODMAD, 1),
            ME.tapped(MOUNTAIN, 4),
        ]),
    Scenario::new("A discarded Vampire with two madness costs is cast for its mana cost")
        .interaction(&[THRILL, BLOODMAD])
        .hand(P0, &[THRILL, BLOODMAD])
        .battlefield(
            P0,
            &[GORGER, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .library(P0, DRAWS)
        .actions(&[
            ME.casts(THRILL),
            ME.picks(GORGER),
            ME.yes(),
            Resolve,
            ME.controls(BLOODMAD, 1),
            ME.tapped(MOUNTAIN, 5),
        ]),
    // The four lands pay for Thrill of Possibility and {1}{R}, not {2}{R}.
    Scenario::new("The madness chosen at the discard is the only one its trigger offers")
        .interaction(&[THRILL, BLOODMAD])
        .hand(P0, &[THRILL, BLOODMAD])
        .battlefield(P0, &[GORGER, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .library(P0, DRAWS)
        .actions(&[
            ME.casts(THRILL),
            ME.picks(GORGER),
            Resolve,
            ME.has(Zone::Graveyard, BLOODMAD, 1),
            Resolve,
            ME.has_cards(Zone::Hand, 2),
        ]),
    Scenario::new("A Vampire discarded to hand size with two madness costs asks which applies")
        .interaction(&[BLOODMAD])
        .at(1, P0, TurnStep::PostcombatMain)
        .hand(
            P0,
            &[
                BLOODMAD, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .battlefield(P0, &[GORGER, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .actions(&[
            advance_to(1, TurnStep::End),
            ME.passes(),
            ME.picks(BLOODMAD),
            ME.picks(GORGER),
            ME.yes(),
            Resolve,
            ME.controls(BLOODMAD, 1),
            ME.tapped(MOUNTAIN, 3),
            ME.has_cards(Zone::Hand, 7),
        ]),
    Scenario::new("A stolen Falkenrath Gorger gives madness to its new controller's Vampires")
        .interaction(&[TREASON, THRILL, NOBLE])
        .hand(P0, &[TREASON, THRILL, NOBLE])
        .battlefield(
            P0,
            &[
                MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, SWAMP, SWAMP, SWAMP,
            ],
        )
        .battlefield(P1, &[GORGER])
        .library(P0, DRAWS)
        .actions(&[
            ME.casts(TREASON),
            Resolve,
            ME.casts(THRILL),
            ME.yes(),
            Resolve,
            ME.controls(NOBLE, 1),
        ]),
    Scenario::new("A Vampire given madness is cast on the opponent's turn")
        .interaction(&[THRILL, NOBLE])
        .hand(P0, &[THRILL, NOBLE])
        .battlefield(P0, &[GORGER, MOUNTAIN, MOUNTAIN, SWAMP, SWAMP, SWAMP])
        .library(P0, DRAWS)
        .actions(&[ME.casts(THRILL), ME.yes(), Resolve, ME.controls(NOBLE, 1)]),
    // P1 controls P0's Gorger, so neither P0 nor P2 owns a card with madness.
    Scenario::new("Only the controller of Falkenrath Gorger among three players has madness")
        .interaction(&[
            TREASON,
            THRILL,
            NOBLE,
            names::ADELINE_RESPLENDENT_CATHAR,
            names::URZA_LORD_HIGH_ARTIFICER,
            names::REKI_THE_HISTORY_OF_KAMIGAWA,
        ])
        .seats(3)
        .format(GameFormat::Commander)
        .at(2, P1, TurnStep::PrecombatMain)
        .command_zone(P0, &[names::ADELINE_RESPLENDENT_CATHAR])
        .command_zone(P1, &[names::URZA_LORD_HIGH_ARTIFICER])
        .command_zone(P2, &[names::REKI_THE_HISTORY_OF_KAMIGAWA])
        .battlefield(P0, &[GORGER, MOUNTAIN, MOUNTAIN, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[THRILL, NOBLE])
        .library(P0, DRAWS)
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P1, &[TREASON])
        .battlefield(P2, &[MOUNTAIN, MOUNTAIN, SWAMP, SWAMP, SWAMP])
        .hand(P2, &[THRILL, NOBLE])
        .library(P2, DRAWS)
        .actions(&[
            THEM.casts(TREASON),
            Resolve,
            THEM.passes(),
            Player(P2).casts(THRILL),
            Resolve,
            Player(P2).has(Zone::Graveyard, NOBLE, 1),
            THEM.passes(),
            ME.casts(THRILL),
            ME.has(Zone::Graveyard, NOBLE, 1),
        ]),
    Scenario::new(
        "The back face of a Vampire card given madness is cast for the front's mana cost",
    )
    .interaction(&[THRILL, VALENTIN])
    .hand(P0, &[THRILL, VALENTIN])
    .battlefield(P0, &[GORGER, MOUNTAIN, MOUNTAIN, SWAMP])
    .library(P0, DRAWS)
    .actions(&[
        ME.casts(THRILL),
        ME.yes(),
        ME.answers(
            DecisionKind::CastOffer,
            Pick::Cast {
                card: VALENTIN,
                face: FaceIx::BACK,
                costs: Castings::NONE.with_keyed(3),
            },
        ),
        Resolve,
        ME.controls(LISETTE, 1),
    ]),
];

pub const ZOMBIES: &[Scenario] = &[
    Scenario::new("From Under the Floorboards cast from hand makes three Zombies and 3 life")
        .hand(P0, &[FLOORBOARDS])
        .battlefield(P0, &[SWAMP; 5])
        .actions(&[
            ME.casts(FLOORBOARDS),
            Resolve,
            ME.controls("Zombie Token", 3),
            ME.tapped("Zombie Token", 3),
            ME.life(23),
        ]),
    Scenario::new("From Under the Floorboards cast for madness makes X Zombies and X life")
        .interaction(&[THRILL])
        .hand(P0, &[THRILL, FLOORBOARDS])
        .battlefield(
            P0,
            &[MOUNTAIN, MOUNTAIN, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP],
        )
        .library(P0, DRAWS)
        .actions(&[
            ME.casts(THRILL),
            ME.yes(),
            ME.x(4),
            Resolve,
            ME.controls("Zombie Token", 4),
            ME.tapped("Zombie Token", 4),
            ME.life(24),
        ]),
    Scenario::new("From Under the Floorboards cast for madness with an X of 0 makes nothing")
        .interaction(&[THRILL])
        .hand(P0, &[THRILL, FLOORBOARDS])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, SWAMP, SWAMP, SWAMP])
        .library(P0, DRAWS)
        .actions(&[
            ME.casts(THRILL),
            ME.yes(),
            ME.x(0),
            Resolve,
            ME.controls("Zombie Token", 0),
            ME.life(20),
        ]),
];

pub const CONTROL: &[Scenario] = &[
    Scenario::new("Welcome to the Fold cast from hand takes a creature of toughness 2")
        .hand(P0, &[FOLD])
        .battlefield(P0, &[ISLAND; 4])
        .battlefield(P1, &[BEARS])
        .actions(&[ME.casts(FOLD), Resolve, ME.controls(BEARS, 1)]),
    Scenario::new("Welcome to the Fold cast from hand leaves a creature of toughness 3")
        .interaction(&[CENTAUR])
        .hand(P0, &[FOLD])
        .battlefield(P0, &[ISLAND; 4])
        .battlefield(P1, &[CENTAUR])
        .actions(&[
            ME.casts(FOLD),
            Resolve,
            THEM.controls(CENTAUR, 1),
            ME.has(Zone::Graveyard, FOLD, 1),
        ]),
    Scenario::new("Welcome to the Fold cast for madness takes a creature of toughness X")
        .interaction(&[THRILL, CENTAUR])
        .hand(P0, &[THRILL, FOLD])
        .battlefield(
            P0,
            &[MOUNTAIN, MOUNTAIN, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND],
        )
        .battlefield(P1, &[CENTAUR])
        .library(P0, DRAWS)
        .actions(&[
            ME.casts(THRILL),
            ME.yes(),
            ME.x(3),
            Resolve,
            ME.controls(CENTAUR, 1),
        ]),
    Scenario::new("Welcome to the Fold may target a creature of toughness above X")
        .interaction(&[THRILL])
        .hand(P0, &[THRILL, FOLD])
        .battlefield(
            P0,
            &[MOUNTAIN, MOUNTAIN, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND],
        )
        .battlefield(P1, &[BEARS])
        .library(P0, DRAWS)
        .actions(&[
            ME.casts(THRILL),
            ME.yes(),
            ME.x(1),
            Resolve,
            THEM.controls(BEARS, 1),
            ME.has(Zone::Graveyard, FOLD, 1),
        ]),
    Scenario::new("Welcome to the Fold reads the toughness of its target as it resolves")
        .interaction(&[names::GIANT_GROWTH])
        .hand(P0, &[FOLD])
        .battlefield(P0, &[ISLAND; 4])
        .hand(P1, &[names::GIANT_GROWTH])
        .battlefield(P1, &[BEARS, names::FOREST])
        .actions(&[
            ME.casts(FOLD),
            THEM.casts(names::GIANT_GROWTH),
            Resolve,
            THEM.pt(BEARS, 5, 5),
            THEM.controls(BEARS, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(GORGER, GIVEN), (FLOORBOARDS, ZOMBIES), (FOLD, CONTROL)];
