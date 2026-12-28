//! Instructions about spells and abilities on the stack: "counter all spells your opponents control
//! and all abilities your opponents control", which counts what it countered, "exile that card with a
//! dream counter on it instead of putting it into your graveyard as it resolves", and a copy whose
//! original gains the keyword the copy does.

use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::names;

const ANSWER: &str = names::GLEN_ELENDRAS_ANSWER;
const DAYDREAMER: &str = names::GOLIATH_DAYDREAMER;
const TYRANT: &str = names::SPINEROCK_TYRANT;
const BOLT: &str = names::LIGHTNING_BOLT;
const COUNTERSPELL: &str = names::COUNTERSPELL;
/// "If Nexus of Fate would be put into a graveyard from anywhere, reveal Nexus of Fate and shuffle it
/// into its owner's library instead."
const NEXUS: &str = names::NEXUS_OF_FATE;
/// "This spell can't be countered."
const UNCOUNTERABLE: &str = names::CARNAGE_TYRANT;
/// "Whenever you cast a creature spell, draw a card."
const WHISPERER: &str = names::BEAST_WHISPERER;
/// "{T}: This creature deals 1 damage to any target."
const PINGER: &str = names::PRODIGAL_SORCERER;
/// A 6/6.
const DREADMAW: &str = names::COLOSSAL_DREADMAW;
/// A 6/4.
const WURM: &str = names::CRAW_WURM;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const FAERIE: &str = "Faerie Token";

const COUNTERS_ALL: &[Scenario] = &[
    Scenario::new("Glen Elendra's Answer counts the spell and two abilities it counters")
        .interaction(&[BOLT, UNCOUNTERABLE, WHISPERER, PINGER])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[ISLAND; 4])
        .hand(P0, &[ANSWER])
        .library(P0, &[ISLAND; 4])
        .battlefield(
            P1,
            &[
                WHISPERER, PINGER, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, MOUNTAIN,
            ],
        )
        .hand(P1, &[UNCOUNTERABLE, BOLT])
        .library(P1, &[FOREST; 4])
        .actions(&[
            THEM.casts(UNCOUNTERABLE),
            THEM.activates(PINGER, 0),
            THEM.targets_player(ME),
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            ME.casts(ANSWER),
            Resolve,
            // The spell that can't be countered stays, resolves, and makes no token.
            ME.controls(FAERIE, 3),
            THEM.has(Zone::Graveyard, BOLT, 1),
            THEM.has(Zone::Hand, FOREST, 0),
            THEM.controls(UNCOUNTERABLE, 1),
            ME.life(20),
        ]),
    Scenario::new("Glen Elendra's Answer leaves its controller's own spell and makes no token")
        .interaction(&[BOLT])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, MOUNTAIN])
        .hand(P0, &[ANSWER, BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            ME.casts(ANSWER),
            Resolve,
            ME.controls(FAERIE, 0),
            Resolve,
            THEM.life(17),
        ]),
];

/// Goliath Daydreamer and the Mountain that pays for Lightning Bolt.
const WITH_BOLT: Scenario = Scenario::setup()
    .interaction(&[BOLT])
    .battlefield(P0, &[DAYDREAMER, MOUNTAIN])
    .hand(P0, &[BOLT])
    .library(P0, &[MOUNTAIN; 4])
    .library(P1, &[ISLAND; 4]);

const EXILES_WITH_A_COUNTER: &[Scenario] = &[
    WITH_BOLT
        .titled("Goliath Daydreamer exiles a spell cast from hand and casts it as it attacks")
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            THEM.life(17),
            ME.has(Zone::Exile, BOLT, 1),
            ME.has(Zone::Graveyard, BOLT, 0),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(DAYDREAMER),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(14),
            // Cast from exile, it has no second dream counter to go back with.
            ME.has(Zone::Graveyard, BOLT, 1),
        ]),
    WITH_BOLT
        .titled("a countered spell is not exiled by Goliath Daydreamer")
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[COUNTERSPELL])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            ME.passes(),
            THEM.casts(COUNTERSPELL),
            ME.has(Zone::Graveyard, BOLT, 1),
            ME.has(Zone::Exile, BOLT, 0),
        ]),
    // CR 616.1: the spell's own replacement applies too, and its controller chooses one.
    Scenario::new("a spell that would shuffle itself away may take a dream counter instead")
        .interaction(&[NEXUS])
        .battlefield(
            P0,
            &[
                DAYDREAMER, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
            ],
        )
        .hand(P0, &[NEXUS])
        .library(P0, &[ISLAND; 4])
        .actions(&[
            ME.casts(NEXUS),
            Resolve,
            Resolve,
            ME.picks(NEXUS),
            ME.has(Zone::Exile, NEXUS, 0),
            ME.has(Zone::Library, NEXUS, 1),
        ]),
];

/// Spinerock Tyrant's controller aims Lightning Bolt at one of two large creatures.
const AT_DREADMAW: Scenario = Scenario::setup()
    .interaction(&[BOLT])
    .permanents(P0, &[Permanent::new(TYRANT), Permanent::new(MOUNTAIN)])
    .hand(P0, &[BOLT])
    .battlefield(P1, &[DREADMAW, WURM]);

const COPIES_WITH_WITHER: &[Scenario] = &[
    AT_DREADMAW
        .titled("Spinerock Tyrant gives wither to a spell and to its copy aimed elsewhere")
        .actions(&[
            ME.casts(BOLT),
            ME.targets(DREADMAW),
            Resolve,
            ME.yes(),
            ME.targets(WURM),
            Resolve,
            THEM.counters(WURM, CounterKind::MinusOne, 3),
            Resolve,
            THEM.counters(DREADMAW, CounterKind::MinusOne, 3),
            THEM.pt(DREADMAW, 3, 3),
        ]),
    AT_DREADMAW
        .titled("a spell that Spinerock Tyrant's controller doesn't copy has no wither")
        .actions(&[
            ME.casts(BOLT),
            ME.targets(DREADMAW),
            Resolve,
            ME.no(),
            Resolve,
            THEM.counters(DREADMAW, CounterKind::MinusOne, 0),
            THEM.pt(DREADMAW, 6, 6),
        ]),
    // The trigger event asks for the single target, and the copy is made of the spell as it last was.
    AT_DREADMAW
        .titled("Spinerock Tyrant copies a spell that was countered in response")
        .battlefield(P1, &[DREADMAW, WURM, ISLAND, ISLAND])
        .hand(P1, &[COUNTERSPELL])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(DREADMAW),
            THEM.casts(COUNTERSPELL),
            Resolve,
            ME.has(Zone::Graveyard, BOLT, 1),
            Resolve,
            ME.yes(),
            ME.targets(WURM),
            Resolve,
            THEM.counters(WURM, CounterKind::MinusOne, 3),
            THEM.counters(DREADMAW, CounterKind::MinusOne, 0),
        ]),
];

pub(super) static BY_CARD: &[(&str, &[Scenario])] = &[
    (ANSWER, COUNTERS_ALL),
    (DAYDREAMER, EXILES_WITH_A_COUNTER),
    (TYRANT, COPIES_WITH_WITHER),
];
