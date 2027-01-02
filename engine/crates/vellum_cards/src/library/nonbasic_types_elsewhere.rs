//! Nonbasic land types read or given off the battlefield: whether a land returned as a cost had one
//! as it last existed there (CR 205.3i, CR 608.2h), land cards in other zones that are Deserts
//! (CR 109.2, CR 205.3i), and desertwalk (CR 702.14c).

use vellum_card::Subtype;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use super::multiplayer::{ADELINE, POD, REKI, URZA, attacks};
use crate::names;

const SAGE: &str = names::WONDERSCAPE_SAGE;
const CHANTER: &str = names::DUNE_CHANTER;
const HAZEZON: &str = names::HAZEZON_SHAPER_OF_SAND;
const SAND_WARRIOR: &str = "Sand Warrior Token";
const NEXUS: &str = names::PLANAR_NEXUS;
const GATE: &str = names::SIMIC_GUILDGATE;
const WASTELAND: &str = names::WASTELAND;
const DESERT: &str = names::RAMUNAP_RUINS;
const PATHWAY: &str = names::BRANCHLOFT_PATHWAY;
const PATHWAY_BACK: &str = "Boulderloft Pathway";
const CYCLER: &str = names::DESERT_OF_THE_MINDFUL;
const COPY_LAND: &str = names::COPY_LAND;
const CAVE: &str = names::URZAS_CAVE;
const ANNEX: &str = names::ANNEX;
const BOLT: &str = names::LIGHTNING_BOLT;
const LIONS: &str = names::SAVANNAH_LIONS;
const BEARS: &str = names::GRIZZLY_BEARS;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const SWAMP: &str = names::SWAMP;

/// "Draw a card. Then discard a card unless that land had a nonbasic land type."
const RETURNED_LAND: &[Scenario] = &[
    Scenario::new("returning a basic land draws a card and then discards one")
        .battlefield(P0, &[SAGE, ISLAND, SWAMP])
        .library(P0, &[LIONS, FOREST])
        .actions(&[
            ME.activates(SAGE, 0),
            ME.picks(ISLAND),
            ME.tapped(SAGE, 1),
            ME.has(Zone::Hand, ISLAND, 1),
            Resolve,
            ME.picks(LIONS),
            ME.has(Zone::Graveyard, LIONS, 1),
            ME.has(Zone::Hand, ISLAND, 1),
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("returning a Gate draws a card and discards none")
        .interaction(&[GATE])
        .battlefield(P0, &[SAGE, GATE, SWAMP])
        .library(P0, &[LIONS, FOREST])
        .actions(&[
            ME.activates(SAGE, 0),
            ME.picks(GATE),
            Resolve,
            ME.has(Zone::Hand, LIONS, 1),
            ME.has_cards(Zone::Hand, 2),
            ME.has_cards(Zone::Graveyard, 0),
        ]),
    Scenario::new("a nonbasic land with no land type doesn't stop the discard")
        .interaction(&[WASTELAND])
        .battlefield(P0, &[SAGE, WASTELAND, SWAMP])
        .library(P0, &[LIONS, FOREST])
        .actions(&[
            ME.activates(SAGE, 0),
            ME.picks(WASTELAND),
            Resolve,
            ME.picks(LIONS),
            ME.has(Zone::Graveyard, LIONS, 1),
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("a land that is every nonbasic land type stops the discard")
        .interaction(&[NEXUS])
        .battlefield(P0, &[SAGE, NEXUS, SWAMP])
        .library(P0, &[LIONS, FOREST])
        .actions(&[
            ME.activates(SAGE, 0),
            ME.picks(NEXUS),
            Resolve,
            ME.has_cards(Zone::Hand, 2),
            ME.has_cards(Zone::Graveyard, 0),
        ]),
    // The Island is no Desert by the time the ability resolves, but it was as it left.
    Scenario::new("a basic land that was a Desert as it was returned stops the discard")
        .interaction(&[CHANTER, BOLT])
        .battlefield(P0, &[SAGE, CHANTER, ISLAND, SWAMP])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BOLT])
        .library(P0, &[LIONS, FOREST])
        .actions(&[
            ME.activates(SAGE, 0),
            ME.picks(ISLAND),
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets(CHANTER),
            Resolve,
            ME.controls(CHANTER, 0),
            Resolve,
            ME.has(Zone::Hand, LIONS, 1),
            ME.has_cards(Zone::Hand, 2),
        ]),
    // Back in the hand it is Copy Land, an enchantment card with no subtypes.
    Scenario::new("a returned Copy Land had the land types it copied")
        .interaction(&[COPY_LAND, CAVE])
        .battlefield(P0, &[SAGE, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[CAVE])
        .hand(P0, &[COPY_LAND])
        .library(P0, &[LIONS, FOREST])
        .actions(&[
            ME.casts(COPY_LAND),
            Resolve,
            ME.picks_up_to(CAVE),
            ME.controls(CAVE, 1),
            ME.activates(SAGE, 0),
            ME.picks(CAVE),
            ME.has(Zone::Hand, COPY_LAND, 1),
            Resolve,
            ME.has(Zone::Hand, LIONS, 1),
            ME.has_cards(Zone::Hand, 2),
        ]),
    Scenario::new("a stolen Gate goes to its owner's hand and stops the discard")
        .interaction(&[ANNEX, GATE])
        .battlefield(P0, &[SAGE, ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[GATE])
        .hand(P0, &[ANNEX])
        .library(P0, &[LIONS, FOREST])
        .actions(&[
            ME.casts(ANNEX),
            ME.targets(GATE),
            Resolve,
            ME.controls(GATE, 1),
            ME.activates(SAGE, 0),
            ME.picks(GATE),
            THEM.has(Zone::Hand, GATE, 1),
            Resolve,
            ME.has(Zone::Hand, LIONS, 1),
            ME.has_cards(Zone::Hand, 1),
        ]),
];

/// "Lands you control and land cards you own that aren't on the battlefield are Deserts", their mana
/// ability, and the life for each land card milled.
const LANDS_ARE_DESERTS: &[Scenario] = &[
    Scenario::new("lands you control are Deserts and tap for any color, and others' aren't")
        .interaction(&[LIONS])
        .battlefield(P0, &[CHANTER, SWAMP])
        .battlefield(P1, &[ISLAND])
        .hand(P0, &[LIONS])
        .actions(&[
            ME.has_subtype(SWAMP, Subtype::Desert, true),
            ME.has_subtype(SWAMP, Subtype::Swamp, true),
            THEM.has_subtype(ISLAND, Subtype::Desert, false),
            ME.casts(LIONS),
            Resolve,
            ME.controls(LIONS, 1),
            ME.tapped(SWAMP, 1),
        ]),
    Scenario::new("milling two land cards gains 2 life")
        .battlefield(P0, &[CHANTER])
        .library(P0, &[FOREST, ISLAND, SWAMP])
        .actions(&[
            ME.activates(CHANTER, 2),
            Resolve,
            ME.has_cards(Zone::Graveyard, 2),
            ME.life(22),
        ]),
    Scenario::new("milling one land card and one creature card gains 1 life")
        .interaction(&[LIONS])
        .battlefield(P0, &[CHANTER])
        .library(P0, &[FOREST, LIONS, SWAMP])
        .actions(&[
            ME.activates(CHANTER, 2),
            Resolve,
            ME.has_cards(Zone::Graveyard, 2),
            ME.life(21),
        ]),
    Scenario::new("a land becomes a Desert as you gain control of it")
        .interaction(&[ANNEX])
        .battlefield(P0, &[CHANTER, ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[FOREST])
        .hand(P0, &[ANNEX])
        .actions(&[
            THEM.has_subtype(FOREST, Subtype::Desert, false),
            ME.casts(ANNEX),
            ME.targets(FOREST),
            Resolve,
            ME.has_subtype(FOREST, Subtype::Desert, true),
        ]),
    Scenario::new("a basic land card in the graveyard is a Desert that Hazezon lets you play")
        .interaction(&[HAZEZON])
        .battlefield(P0, &[CHANTER, HAZEZON])
        .graveyard(P0, &[FOREST])
        .actions(&[
            ME.plays(FOREST),
            ME.controls(FOREST, 1),
            Resolve,
            ME.controls(SAND_WARRIOR, 2),
        ]),
    Scenario::new("a modal land's back face in the graveyard is a Desert that Hazezon lets you play")
        .interaction(&[HAZEZON, PATHWAY])
        .battlefield(P0, &[CHANTER, HAZEZON])
        .graveyard(P0, &[PATHWAY])
        .actions(&[
            // To play the front face, to play the back face, to activate Dune Chanter, or to pass.
            ME.deciding(DecisionKind::Priority, 4),
            ME.plays(PATHWAY_BACK),
            ME.has(Zone::Graveyard, PATHWAY, 0),
            Resolve,
            ME.controls(SAND_WARRIOR, 2),
        ]),
    Scenario::new("a modal land in the graveyard without Dune Chanter offers neither face")
        .interaction(&[HAZEZON, PATHWAY, BOLT])
        .battlefield(P0, &[HAZEZON, MOUNTAIN])
        .hand(P0, &[BOLT])
        .graveyard(P0, &[PATHWAY])
        .actions(&[
            // To cast Lightning Bolt, or to pass.
            ME.deciding(DecisionKind::Priority, 2),
        ]),
    Scenario::new("an opponent's lands are Deserts to desertwalk")
        .interaction(&[HAZEZON])
        .battlefield(P0, &[HAZEZON])
        .battlefield(P1, &[CHANTER, ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.passes(),
            ME.attacks_with(HAZEZON),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
            THEM.controls(CHANTER, 1),
        ]),
];

/// Desertwalk, "You may play Desert lands from your graveyard" and "Whenever a Desert you control
/// enters".
const DESERTS: &[Scenario] = &[
    Scenario::new("a Desert played from the graveyard makes two Sand Warriors")
        .interaction(&[DESERT])
        .battlefield(P0, &[HAZEZON])
        .graveyard(P0, &[DESERT, FOREST])
        .hand(P0, &[ISLAND])
        .actions(&[
            ME.plays(DESERT),
            ME.controls(DESERT, 1),
            ME.has(Zone::Graveyard, DESERT, 0),
            Resolve,
            ME.controls(SAND_WARRIOR, 2),
        ]),
    Scenario::new("a land that isn't a Desert makes no Sand Warriors")
        .battlefield(P0, &[HAZEZON])
        .hand(P0, &[FOREST])
        .actions(&[ME.plays(FOREST), ME.controls(SAND_WARRIOR, 0)]),
    Scenario::new("a Desert in the graveyard can't be cycled from there")
        .interaction(&[CYCLER])
        .battlefield(P0, &[HAZEZON, ISLAND, ISLAND])
        .graveyard(P0, &[CYCLER])
        .actions(&[
            // To play the land, or to pass.
            ME.deciding(DecisionKind::Priority, 2),
            ME.can_activate(CYCLER, false),
            ME.plays(CYCLER),
            ME.tapped(CYCLER, 1),
        ]),
    Scenario::new(
        "a Desert in the graveyard is played in a main phase as the one land of the turn",
    )
    .interaction(&[DESERT, BOLT])
    .at(1, P0, TurnStep::Upkeep)
    .battlefield(P0, &[HAZEZON, MOUNTAIN])
    .hand(P0, &[BOLT])
    .library(P0, &[ISLAND])
    .graveyard(P0, &[DESERT, DESERT])
    .actions(&[
        // To cast Lightning Bolt, or to pass.
        ME.deciding(DecisionKind::Priority, 2),
        advance_to(1, TurnStep::PrecombatMain),
        ME.plays(DESERT),
        Resolve,
        ME.controls(SAND_WARRIOR, 2),
        ME.deciding(DecisionKind::Priority, 2),
        ME.has(Zone::Graveyard, DESERT, 1),
    ]),
    Scenario::new("an opponent can't play a Desert from their graveyard")
        .interaction(&[DESERT, BOLT])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[HAZEZON])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BOLT])
        .graveyard(P1, &[DESERT])
        .actions(&[
            // To cast Lightning Bolt, or to pass.
            THEM.deciding(DecisionKind::Priority, 2),
        ]),
    Scenario::new("desertwalk evades a player who controls a Desert")
        .interaction(&[DESERT])
        .battlefield(P0, &[HAZEZON])
        .battlefield(P1, &[BEARS, DESERT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(HAZEZON),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
        ]),
    // The attacker's own Desert does nothing for desertwalk.
    Scenario::new("a creature with desertwalk is blocked by a player who controls no Desert")
        .interaction(&[DESERT])
        .battlefield(P0, &[HAZEZON, DESERT])
        .battlefield(P1, &[BEARS, ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(HAZEZON),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(20),
            THEM.controls(BEARS, 0),
        ]),
    POD.titled("desertwalk asks only the player it attacks for a Desert")
        .interaction(&[DESERT, ADELINE, URZA, REKI])
        .battlefield(P0, &[HAZEZON])
        .battlefield(P1, &[DESERT])
        .battlefield(P2, &[BEARS, ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(HAZEZON),
            attacks(ME, Player(P2)),
            Player(P2).chooses(DecisionKind::Blocker, BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            Player(P2).life(40),
            Player(P2).controls(BEARS, 0),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (SAGE, RETURNED_LAND),
    (CHANTER, LANDS_ARE_DESERTS),
    (HAZEZON, DESERTS),
];
