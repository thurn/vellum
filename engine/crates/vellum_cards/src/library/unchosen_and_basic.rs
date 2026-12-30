//! "All permanents that weren't chosen this way phase out"
//! ([`vellum_card::ChoiceEffect::PhaseOutUnchosen`]), scrying one card more
//! ([`vellum_card::Replacement::scries_plus`]), and lands on the battlefield and in a library
//! that become basic ([`vellum_card::Modification::AddSupertypes`] on
//! [`vellum_card::Objects::Everywhere`]).

use vellum_card::{Subtype, Zone};
use vellum_engine::TurnStep;
use vellum_scenario::{P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const DISCIPLE: &str = names::DISCIPLE_OF_CAELUS_NIN;
const KENESSOS: &str = names::KENESSOS_PRIEST_OF_THASSA;
const PURIFIER: &str = names::ROOTPATH_PURIFIER;
const BEARS: &str = props::GREEN_CREATURE.card;
const CAT: &str = props::GREEN_WHITE_CREATURE.card;
const STRENGTH: &str = names::HOLY_STRENGTH;
/// "Create two 1/1 white Soldier creature tokens."
const ALARM: &str = names::RAISE_THE_ALARM;
const MURDER: &str = names::MURDER;
const PREORDAIN: &str = names::PREORDAIN;
const OCTOPUS: &str = names::GIANT_OCTOPUS;
const PRIEST: &str = names::CONTAINMENT_PRIEST;
const GROWTH: &str = names::RAMPANT_GROWTH;
const MARKET: &str = names::CORNERED_MARKET;
const COURSER: &str = names::COURSER_OF_KRUPHIX;
const MOON: &str = names::BLOOD_MOON;
const ANNEX: &str = names::ANNEX;
const WASTELAND: &str = names::WASTELAND;
const SOLDIER: &str = "Soldier Token";
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const FOREST: &str = names::FOREST;
const MOUNTAIN: &str = names::MOUNTAIN;

/// Player 0 casts Disciple of Caelus Nin with five Plains.
const fn disciple(name: &'static str) -> Scenario {
    Scenario::new(name)
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[DISCIPLE])
        .library(P0, &[ISLAND; 4])
        .library(P1, &[ISLAND; 4])
}

/// Each player keeps up to five permanents, the rest phase out together, and none phases in while
/// the creature is on the battlefield.
const UNCHOSEN: &[Scenario] = &[
    disciple("Disciple of Caelus Nin leaves only itself and what each player chose")
        .battlefield(P1, &[BEARS, CAT, ISLAND])
        .actions(&[
            ME.casts(DISCIPLE),
            Resolve,
            Resolve,
            ME.picks_up_to(PLAINS),
            ME.picks_up_to(PLAINS),
            ME.done_picking(),
            // Nothing phases out before the last player has chosen.
            THEM.controls(CAT, 1),
            ME.controls(PLAINS, 5),
            THEM.picks_up_to(BEARS),
            THEM.done_picking(),
            ME.controls(DISCIPLE, 1),
            ME.controls(PLAINS, 2),
            THEM.controls(BEARS, 1),
            THEM.controls(CAT, 0),
            THEM.controls(ISLAND, 0),
            advance_to(2, TurnStep::Upkeep),
            THEM.controls(CAT, 0),
            THEM.controls(ISLAND, 0),
        ]),
    disciple("a sixth permanent phases out though its player chose five")
        .battlefield(P1, &[BEARS, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(DISCIPLE),
            Resolve,
            Resolve,
            ME.done_picking(),
            THEM.picks_up_to(ISLAND),
            THEM.picks_up_to(ISLAND),
            THEM.picks_up_to(ISLAND),
            THEM.picks_up_to(ISLAND),
            THEM.picks_up_to(ISLAND),
            ME.controls(DISCIPLE, 1),
            ME.controls(PLAINS, 0),
            THEM.controls(ISLAND, 5),
            THEM.controls(BEARS, 0),
        ]),
    disciple("a chosen Aura phases out with the creature that nobody chose")
        .interaction(&[STRENGTH])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, BEARS])
        .hand(P0, &[DISCIPLE, STRENGTH])
        .actions(&[
            ME.casts(STRENGTH),
            Resolve,
            ME.pt(BEARS, 3, 4),
            ME.casts(DISCIPLE),
            Resolve,
            Resolve,
            ME.picks_up_to(STRENGTH),
            ME.done_picking(),
            ME.controls(DISCIPLE, 1),
            ME.controls(BEARS, 0),
            ME.controls(STRENGTH, 0),
            ME.has(Zone::Graveyard, STRENGTH, 0),
        ]),
    disciple("a player who chooses one token of two keeps that one")
        .interaction(&[ALARM])
        .hand(P1, &[ALARM])
        .permanents(P1, &[Permanent::token(SOLDIER), Permanent::token(SOLDIER)])
        .actions(&[
            ME.casts(DISCIPLE),
            Resolve,
            Resolve,
            ME.done_picking(),
            THEM.picks_up_to(SOLDIER),
            THEM.done_picking(),
            THEM.controls(SOLDIER, 1),
        ]),
    // It is not on the battlefield as its ability resolves, so its rule holds nothing out.
    disciple("Disciple of Caelus Nin killed in response keeps nothing phased out for long")
        .interaction(&[MURDER])
        .battlefield(P1, &[BEARS, SWAMP, SWAMP, SWAMP])
        .hand(P1, &[MURDER])
        .actions(&[
            ME.casts(DISCIPLE),
            Resolve,
            ME.passes(),
            THEM.casts(MURDER),
            THEM.targets(DISCIPLE),
            Resolve,
            ME.has(Zone::Graveyard, DISCIPLE, 1),
            Resolve,
            ME.done_picking(),
            THEM.done_picking(),
            // With nothing left that anyone can do, the game goes on to the opponent's turn.
            ME.controls(PLAINS, 0),
            advance_to(2, TurnStep::Upkeep),
            THEM.controls(BEARS, 1),
            THEM.controls(SWAMP, 3),
            ME.controls(PLAINS, 0),
        ]),
    disciple("permanents phase in at the next untap step once Disciple of Caelus Nin has died")
        .interaction(&[MURDER])
        .battlefield(P1, &[BEARS, SWAMP, SWAMP, SWAMP])
        .hand(P1, &[MURDER])
        .actions(&[
            ME.casts(DISCIPLE),
            Resolve,
            Resolve,
            ME.done_picking(),
            THEM.picks_up_to(SWAMP),
            THEM.picks_up_to(SWAMP),
            THEM.picks_up_to(SWAMP),
            THEM.done_picking(),
            THEM.controls(BEARS, 0),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.controls(BEARS, 0),
            THEM.casts(MURDER),
            Resolve,
            ME.has(Zone::Graveyard, DISCIPLE, 1),
            // Its leaving phases nothing in by itself.
            THEM.controls(BEARS, 0),
            advance_to(3, TurnStep::Upkeep),
            ME.controls(PLAINS, 5),
            THEM.controls(BEARS, 0),
            advance_to(4, TurnStep::Upkeep),
            THEM.controls(BEARS, 1),
        ]),
    disciple("three players choose what to keep in turn order")
        .seats(3)
        .battlefield(P1, &[BEARS, ISLAND])
        .battlefield(P2, &[CAT, ISLAND])
        .actions(&[
            ME.casts(DISCIPLE),
            Resolve,
            Resolve,
            ME.done_picking(),
            Player(P1).picks_up_to(BEARS),
            Player(P1).done_picking(),
            Player(P2).picks_up_to(CAT),
            Player(P2).done_picking(),
            Player(P1).controls(BEARS, 1),
            Player(P1).controls(ISLAND, 0),
            Player(P2).controls(CAT, 1),
            Player(P2).controls(ISLAND, 0),
        ]),
];

/// Kenessos adds a card to its controller's scry, and to no other player's.
const ONE_MORE: &[Scenario] = &[
    Scenario::new("Kenessos has its controller scry three cards for Preordain")
        .interaction(&[PREORDAIN])
        .battlefield(P0, &[KENESSOS, ISLAND])
        .hand(P0, &[PREORDAIN])
        .library(P0, &[BEARS, CAT, PLAINS, SWAMP, FOREST])
        .actions(&[
            ME.casts(PREORDAIN),
            Resolve,
            ME.picks_up_to(BEARS),
            ME.picks_up_to(CAT),
            ME.picks_up_to(PLAINS),
            ME.has(Zone::Hand, SWAMP, 1),
            ME.library_top(&[FOREST, BEARS, CAT, PLAINS]),
        ]),
    Scenario::new("Kenessos leaves an opponent's scry alone")
        .interaction(&[PREORDAIN])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[KENESSOS])
        .battlefield(P1, &[ISLAND])
        .hand(P1, &[PREORDAIN])
        .library(P1, &[BEARS, CAT, PLAINS, SWAMP])
        .actions(&[
            THEM.casts(PREORDAIN),
            Resolve,
            THEM.picks_up_to(BEARS),
            THEM.picks_up_to(CAT),
            THEM.has(Zone::Hand, PLAINS, 1),
        ]),
    Scenario::new("Kenessos puts an Octopus from the top of the library onto the battlefield")
        .interaction(&[OCTOPUS])
        .battlefield(P0, &[KENESSOS, ISLAND, ISLAND, ISLAND, ISLAND])
        .library(P0, &[OCTOPUS, PLAINS])
        .actions(&[
            ME.activates(KENESSOS, 1),
            Resolve,
            ME.yes(),
            ME.controls(OCTOPUS, 1),
            stack(0),
            ME.library_top(&[PLAINS]),
        ]),
    Scenario::new("an Octopus that its player declines may go to the bottom")
        .interaction(&[OCTOPUS])
        .battlefield(P0, &[KENESSOS, ISLAND, ISLAND, ISLAND, ISLAND])
        .library(P0, &[OCTOPUS, PLAINS])
        .actions(&[
            ME.activates(KENESSOS, 1),
            Resolve,
            ME.no(),
            ME.yes(),
            ME.controls(OCTOPUS, 0),
            ME.library_top(&[PLAINS, OCTOPUS]),
        ]),
    Scenario::new("an Octopus exiled as it would enter leaves the next card alone")
        .interaction(&[OCTOPUS, PRIEST])
        .battlefield(P0, &[KENESSOS, ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[PRIEST])
        .library(P0, &[OCTOPUS, PLAINS, SWAMP])
        .actions(&[
            ME.activates(KENESSOS, 1),
            Resolve,
            ME.yes(),
            // Nobody looked at the Plains, so there is nothing to put on the bottom.
            ME.has(Zone::Exile, OCTOPUS, 1),
            stack(0),
            ME.library_top(&[PLAINS, SWAMP]),
        ]),
    Scenario::new("Kenessos may leave the card it looked at on top")
        .battlefield(P0, &[KENESSOS, ISLAND, ISLAND, ISLAND, ISLAND])
        .library(P0, &[BEARS, PLAINS])
        .actions(&[
            ME.activates(KENESSOS, 1),
            Resolve,
            // The Bears are no sea monster, so the only question is about the bottom.
            ME.no(),
            ME.library_top(&[BEARS, PLAINS]),
        ]),
    Scenario::new("Kenessos asks nothing about an empty library")
        .battlefield(P0, &[KENESSOS, ISLAND, ISLAND, ISLAND, ISLAND])
        .library(P0, &[])
        .actions(&[
            ME.activates(KENESSOS, 1),
            Resolve,
            stack(0),
            ME.controls(KENESSOS, 1),
        ]),
];

/// Lands of the controller's and land cards in their library are basic.
const BASIC: &[Scenario] = &[
    Scenario::new("Rampant Growth finds a nonbasic land card in Rootpath Purifier's library")
        .interaction(&[GROWTH, WASTELAND])
        .battlefield(P0, &[PURIFIER, FOREST, FOREST])
        .hand(P0, &[GROWTH])
        .library(P0, &[BEARS, WASTELAND, ISLAND])
        .actions(&[
            ME.casts(GROWTH),
            Resolve,
            ME.picks_up_to(WASTELAND),
            ME.controls(WASTELAND, 1),
        ]),
    Scenario::new("Rootpath Purifier doesn't make an opponent's land cards basic")
        .interaction(&[GROWTH, WASTELAND])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[PURIFIER])
        .battlefield(P1, &[FOREST, FOREST])
        .hand(P1, &[GROWTH])
        .library(P1, &[WASTELAND, ISLAND])
        .actions(&[
            THEM.casts(GROWTH),
            Resolve,
            THEM.picks_up_to(ISLAND),
            THEM.controls(ISLAND, 1),
            THEM.controls(WASTELAND, 0),
        ]),
    // "Players can't play nonbasic lands with the same name as a nontoken permanent."
    Scenario::new("a land made basic in the library is no nonbasic land to Cornered Market")
        .interaction(&[MARKET, COURSER, WASTELAND])
        .battlefield(P0, &[PURIFIER, COURSER])
        .battlefield(P1, &[MARKET, WASTELAND])
        .library(P0, &[WASTELAND, ISLAND])
        .actions(&[ME.plays(WASTELAND), ME.controls(WASTELAND, 1)]),
    // The effect that makes the land basic changes what Blood Moon applies to, so it goes first
    // whichever came first (see CR 613.8a).
    Scenario::new("Blood Moon changes no land that Rootpath Purifier made basic")
        .interaction(&[MOON, WASTELAND])
        .battlefield(P0, &[PURIFIER, WASTELAND])
        .battlefield(P1, &[MOON, WASTELAND])
        .actions(&[
            ME.has_subtype(WASTELAND, Subtype::Mountain, false),
            THEM.has_subtype(WASTELAND, Subtype::Mountain, true),
        ]),
    Scenario::new("a nonbasic land becomes basic as Rootpath Purifier's controller steals it")
        .interaction(&[MOON, WASTELAND, ANNEX])
        .battlefield(P0, &[PURIFIER, ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[MOON, WASTELAND, MOUNTAIN])
        .hand(P0, &[ANNEX])
        .actions(&[
            THEM.has_subtype(WASTELAND, Subtype::Mountain, true),
            ME.casts(ANNEX),
            ME.targets(WASTELAND),
            Resolve,
            ME.has_subtype(WASTELAND, Subtype::Mountain, false),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (DISCIPLE, UNCHOSEN),
    (KENESSOS, ONE_MORE),
    (PURIFIER, BASIC),
];
