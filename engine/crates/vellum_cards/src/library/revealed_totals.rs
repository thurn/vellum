//! "Put up to two ... cards with total mana value less than or equal to the sacrificed
//! artifact's mana value from among them": a count and a total that bind separately, over
//! cards every player is shown
//! ([CR 701.20a](https://yawgatog.com/resources/magic-rules/#R70120a): "To reveal a card, show
//! that card to all players for a brief time."). Beside it, the reveals that ask nothing and
//! the private look that may be declined.

use vellum_engine::Zone;
use vellum_scenario::{P0, Scenario};
use vellum_scenario_types::{ME, Resolve};

use crate::names;

const VAT: &str = names::SMELTING_VAT;
const DYNAMO: &str = names::THRAN_DYNAMO;
const MANALITH: &str = names::MANALITH;
const STONE: &str = names::MIND_STONE;
const RING: &str = names::SOL_RING;
const MUXUS: &str = names::MUXUS_GOBLIN_GRANDEE;
const PIKER: &str = names::GOBLIN_PIKER;
const ATLAS: &str = names::PLANAR_ATLAS;

/// A budget of 4: the artifact of 3 and then the one of 1 fit, and the one of 2 never does
/// beside the first.
const OVER_BUDGET: Scenario =
    Scenario::new("Smelting Vat puts no pair over the sacrificed artifact's mana value")
        .interaction(&[DYNAMO, MANALITH, STONE, RING])
        .battlefield(P0, &[VAT, DYNAMO, names::SWAMP])
        .library(P0, &[MANALITH, STONE, RING, names::ISLAND])
        .actions(&[
            ME.activates(VAT, 0),
            Resolve,
            ME.picks_up_to(MANALITH),
            ME.picks_up_to(RING),
            ME.has(Zone::Battlefield, MANALITH, 1),
            ME.has(Zone::Battlefield, RING, 1),
            ME.has(Zone::Library, STONE, 1),
        ]);

const NOTHING_TAKEN: Scenario = Scenario::new("Smelting Vat may put nothing onto the battlefield")
    .interaction(&[DYNAMO, STONE])
    .battlefield(P0, &[VAT, DYNAMO, names::SWAMP])
    .library(P0, &[STONE, names::ISLAND])
    .actions(&[
        ME.activates(VAT, 0),
        Resolve,
        ME.done_picking(),
        ME.has(Zone::Library, STONE, 1),
        ME.has(Zone::Library, names::ISLAND, 1),
    ]);

const TWO_HITS: Scenario = Scenario::new("Muxus puts every Goblin it reveals onto the battlefield")
    .interaction(&[MUXUS])
    .hand(P0, &[MUXUS])
    .battlefield(P0, &[names::MOUNTAIN; 6])
    .library(
        P0,
        &[PIKER, names::ISLAND, PIKER, names::ISLAND, names::ISLAND],
    )
    .actions(&[
        ME.casts(MUXUS),
        Resolve,
        Resolve,
        ME.has(Zone::Battlefield, PIKER, 2),
        ME.has(Zone::Library, names::ISLAND, 3),
    ]);

const DECLINED_LOOK: Scenario =
    Scenario::new("A declined Planar Atlas look leaves the library as it was")
        .interaction(&[ATLAS])
        .hand(P0, &[ATLAS])
        .battlefield(P0, &[names::ISLAND; 2])
        .library(P0, &[names::SWAMP, names::FOREST])
        .actions(&[
            ME.casts(ATLAS),
            Resolve,
            Resolve,
            ME.no(),
            ME.library_top(&[names::SWAMP, names::FOREST]),
        ]);

pub const SCENARIOS: &[Scenario] = &[OVER_BUDGET, NOTHING_TAKEN, TWO_HITS, DECLINED_LOOK];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (VAT, &[OVER_BUDGET, NOTHING_TAKEN]),
    (MUXUS, &[TWO_HITS]),
    (ATLAS, &[DECLINED_LOOK]),
];
