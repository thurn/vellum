//! Triggers when one or more cards are put into a library from anywhere
//! (`TriggerEvent::PutIntoLibrary`) and when a player mills one or more cards in an instruction
//! (`TriggerEvent::MillsBatch`): Dutiful Knowledge Seeker, Wan Shi Tong, All-Knowing and Lo and Li,
//! Royal Advisors.

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{GameFormat, P0, P1, P2, Scenario};
use vellum_scenario_types::{ME, Pick, Player, Resolve, THEM, stack};

use crate::{names, props};

const SEEKER: &str = names::DUTIFUL_KNOWLEDGE_SEEKER;
const LO_AND_LI: &str = names::LO_AND_LI_ROYAL_ADVISORS;
const WAN_SHI_TONG: &str = names::WAN_SHI_TONG_ALL_KNOWING;
const OFFICIAL: &str = names::CORRUPT_COURT_OFFICIAL;
const TIMETWISTER: &str = names::TIMETWISTER;
const OPT: &str = names::OPT;
const DECEPTION: &str = names::DECEPTION;
const WHETSTONE: &str = names::WHETSTONE;
const VANILLA: &str = props::VANILLA.card;
const ISLAND: &str = names::ISLAND;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;
const SPIRIT: &str = "Spirit Token";

/// "Whenever one or more cards are put into a library from anywhere, put a +1/+1 counter on this
/// creature." Covers putting a card into an empty library, simultaneous moves into two libraries
/// (once per simultaneous move event), and excluding library reordering such as scry.
const PUT_INTO_LIBRARY: &[Scenario] = &[
    Scenario::new("putting a graveyard card into an empty library triggers once")
        .battlefield(P0, &[SEEKER, ISLAND, ISLAND, ISLAND])
        .graveyard(P1, &[PLAINS, MOUNTAIN])
        .library(P1, &[])
        .actions(&[
            ME.activates(SEEKER, 1),
            ME.targets(PLAINS),
            Resolve,
            Resolve,
            ME.pt(SEEKER, 3, 3),
            THEM.has_cards(Zone::Library, 1),
        ]),
    Scenario::new("simultaneous moves into two libraries trigger once")
        .battlefield(P0, &[SEEKER, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[TIMETWISTER, PLAINS])
        .graveyard(P0, &[MOUNTAIN])
        .library(
            P0,
            &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND],
        )
        .hand(P1, &[FOREST])
        .graveyard(P1, &[SWAMP])
        .library(
            P1,
            &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND],
        )
        .actions(&[
            ME.casts(TIMETWISTER),
            Resolve,
            stack(1),
            Resolve,
            ME.pt(SEEKER, 3, 3),
        ]),
    Scenario::new("reordering a library with scry does not trigger")
        .interaction(&[OPT])
        .battlefield(P0, &[SEEKER, ISLAND])
        .hand(P0, &[OPT])
        .library(P0, &[PLAINS, FOREST])
        .actions(&[
            ME.casts(OPT),
            Resolve,
            ME.picks_up_to(PLAINS),
            stack(0),
            ME.pt(SEEKER, 2, 2),
        ]),
];

/// "When Wan Shi Tong enters, target nonland permanent's owner puts it into their library second
/// from the top or on the bottom. Whenever one or more cards are put into a library from anywhere,
/// create two 1/1 colorless Spirit creature tokens..."
const WAN_SHI_TONG_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("putting a nonland permanent into an empty library triggers once")
            .hand(P0, &[WAN_SHI_TONG])
            .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
            .battlefield(P1, &[VANILLA])
            .library(P1, &[])
            .actions(&[
                ME.casts(WAN_SHI_TONG),
                Resolve,
                ME.targets(VANILLA),
                Resolve,
                THEM.yes(),
                stack(1),
                Resolve,
                THEM.has_cards(Zone::Library, 1),
                ME.controls(SPIRIT, 2),
            ]),
    ];

/// "Whenever an opponent discards a card or mills one or more cards, put a +1/+1 counter on each
/// Advisor you control." Triggers individually on discards, once per mill batch by each opponent,
/// and not at all on an empty mill.
const MILL_BATCH_AND_DISCARD: &[Scenario] = &[
    Scenario::new("milling four cards triggers once and puts a counter on two Advisors")
        .interaction(&[OFFICIAL])
        .battlefield(P0, &[LO_AND_LI, OFFICIAL, SWAMP, SWAMP, SWAMP])
        .library(P1, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.activates(LO_AND_LI, 2),
            ME.targets_player(THEM),
            Resolve,
            stack(1),
            Resolve,
            ME.pt(LO_AND_LI, 4, 4),
            ME.pt(OFFICIAL, 2, 2),
            THEM.has_cards(Zone::Graveyard, 4),
        ]),
    Scenario::new("milling an empty library does not trigger")
        .battlefield(P0, &[LO_AND_LI, SWAMP, SWAMP, SWAMP])
        .library(P1, &[])
        .actions(&[
            ME.activates(LO_AND_LI, 2),
            ME.targets_player(THEM),
            Resolve,
            stack(0),
            ME.pt(LO_AND_LI, 3, 3),
        ]),
    Scenario::new("discarding two cards triggers twice")
        .interaction(&[DECEPTION])
        .battlefield(P0, &[LO_AND_LI, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[DECEPTION])
        .hand(P1, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(DECEPTION),
            Resolve,
            Resolve,
            Resolve,
            ME.pt(LO_AND_LI, 5, 5),
        ]),
    Scenario::new("each opponent milling in a three-player game triggers once per opponent")
        .interaction(&[WHETSTONE])
        .seats(3)
        .format(GameFormat::Commander)
        .at(1, P0, TurnStep::PrecombatMain)
        .command_zone(P0, &[VANILLA])
        .command_zone(P1, &[VANILLA])
        .command_zone(P2, &[VANILLA])
        .battlefield(P0, &[LO_AND_LI, WHETSTONE, ISLAND, ISLAND, ISLAND])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND, ISLAND])
        .library(P2, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            Player(P0).activates(WHETSTONE, 0),
            Resolve,
            Player(P0).answers(
                DecisionKind::TriggerOrder,
                Pick::Trigger {
                    card: LO_AND_LI,
                    ability: 1,
                },
            ),
            Resolve,
            Resolve,
            Player(P0).pt(LO_AND_LI, 5, 5),
            Player(P1).has_cards(Zone::Graveyard, 2),
            Player(P2).has_cards(Zone::Graveyard, 2),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (SEEKER, PUT_INTO_LIBRARY),
    (WAN_SHI_TONG, WAN_SHI_TONG_SCENARIOS),
    (LO_AND_LI, MILL_BATCH_AND_DISCARD),
];
