//! Controlling opponents while they search their libraries and exiling what they find with
//! permission to play it using mana of any color
//! ([`vellum_card::Governed::ControlSearchAndExileFound`]).

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use super::multiplayer::{ADELINE, POD, REKI, URZA};
use crate::names;

const AGENT: &str = names::OPPOSITION_AGENT;
const TUTOR: &str = names::DEMONIC_TUTOR;
const WILDS: &str = names::EVOLVING_WILDS;
const BOLT: &str = names::LIGHTNING_BOLT;
const SWAMP: &str = names::SWAMP;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const PLAINS: &str = names::PLAINS;
const MOUNTAIN: &str = names::MOUNTAIN;

pub const SCENARIOS: &[Scenario] = &[
    Scenario::new("Opposition Agent exiles a tutored spell and casts it with any color mana")
        .interaction(&[TUTOR, BOLT])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[AGENT, SWAMP])
        .battlefield(P1, &[SWAMP, SWAMP])
        .hand(P1, &[TUTOR])
        .library(P1, &[BOLT, ISLAND])
        .actions(&[
            THEM.casts(TUTOR),
            Resolve,
            // P0 controls P1 during the search and picks Lightning Bolt, which P1 exiles.
            Action::answer(P0, DecisionKind::ChooseObject, Pick::Card { card: BOLT }),
            THEM.has(Zone::Hand, BOLT, 0),
            THEM.has(Zone::Exile, BOLT, 1),
            advance_to(3, TurnStep::PrecombatMain),
            // P0 casts Lightning Bolt from P1's exile spending black mana as red.
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            THEM.has(Zone::Exile, BOLT, 0),
            THEM.has(Zone::Graveyard, BOLT, 1),
        ]),
    Scenario::new("Opposition Agent exiles a fetched land and plays it on its controller's turn")
        .interaction(&[WILDS])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[AGENT])
        .battlefield(P1, &[WILDS])
        .library(P1, &[FOREST, PLAINS])
        .actions(&[
            THEM.activates(WILDS, 0),
            Resolve,
            Action::answer(P0, DecisionKind::ChooseUpTo, Pick::Card { card: FOREST }),
            THEM.controls(FOREST, 0),
            THEM.has(Zone::Exile, FOREST, 1),
            advance_to(3, TurnStep::PrecombatMain),
            ME.plays(FOREST),
            ME.controls(FOREST, 1),
            THEM.has(Zone::Exile, FOREST, 0),
        ]),
    Scenario::new("Opposition Agent can fail to find on an opponent's quality search")
        .interaction(&[WILDS])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[AGENT])
        .battlefield(P1, &[WILDS])
        .library(P1, &[FOREST, PLAINS])
        .actions(&[
            THEM.activates(WILDS, 0),
            Resolve,
            Action::answer(P0, DecisionKind::ChooseUpTo, Pick::Done),
            THEM.controls(FOREST, 0),
            THEM.has(Zone::Exile, FOREST, 0),
            THEM.has_cards(Zone::Library, 2),
        ]),
    Scenario::new(
        "Exiled card stays playable after Opposition Agent leaves and next search is normal",
    )
    .interaction(&[TUTOR, BOLT])
    .at(2, P1, TurnStep::PrecombatMain)
    .battlefield(P0, &[AGENT, SWAMP])
    .battlefield(P1, &[SWAMP, SWAMP, SWAMP, SWAMP, MOUNTAIN])
    .hand(P1, &[TUTOR, TUTOR, BOLT])
    .library(P1, &[BOLT, ISLAND, PLAINS])
    .actions(&[
        THEM.casts(TUTOR),
        Resolve,
        Action::answer(P0, DecisionKind::ChooseObject, Pick::Card { card: BOLT }),
        THEM.has(Zone::Exile, BOLT, 1),
        // Remove Opposition Agent.
        THEM.casts(BOLT),
        THEM.targets(AGENT),
        Resolve,
        ME.controls(AGENT, 0),
        // Second search is controlled by P1 normally and puts Island into hand.
        THEM.casts(TUTOR),
        Resolve,
        THEM.picks(ISLAND),
        THEM.has(Zone::Hand, ISLAND, 1),
        advance_to(3, TurnStep::PrecombatMain),
        // Previously exiled Lightning Bolt is still playable by P0.
        ME.casts(BOLT),
        ME.targets_player(THEM),
        Resolve,
        THEM.life(17),
    ]),
    POD.titled("Competing Opposition Agents resolve control by timestamp in a three-player game")
        .interaction(&[TUTOR, ADELINE, URZA, REKI])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[AGENT])
        .battlefield(P1, &[SWAMP, SWAMP])
        .hand(P1, &[TUTOR])
        .library(P1, &[PLAINS, FOREST, ISLAND])
        .battlefield(P2, &[SWAMP, SWAMP, SWAMP])
        .hand(P2, &[AGENT])
        .actions(&[
            // P2 casts Opposition Agent later, giving P2's Opposition Agent the newer timestamp.
            Player(P2).casts(AGENT),
            advance_to(2, TurnStep::PrecombatMain),
            Player(P1).casts(TUTOR),
            Resolve,
            // P2 controls P1's search (newer timestamp) and chooses Forest.
            Action::answer(P2, DecisionKind::ChooseObject, Pick::Card { card: FOREST }),
            // P2 (controlling P1) chooses which Opposition Agent's exile replacement applies
            // (Pick::Card selects P0's earlier-entered Opposition Agent), so P0 may play Forest.
            Action::answer(P2, DecisionKind::ChooseObject, Pick::Card { card: AGENT }),
            Player(P1).has(Zone::Exile, FOREST, 1),
            advance_to(3, TurnStep::BeginningOfCombat),
            Player(P2).passes(),
            Player(P2).done_attacking(),
            advance_to(4, TurnStep::PrecombatMain),
            Player(P0).plays(FOREST),
            Player(P0).controls(FOREST, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(AGENT, SCENARIOS)];
