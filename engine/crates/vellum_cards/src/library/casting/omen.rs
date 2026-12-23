//! Rules-library scenarios for omen cards
//! ([CR 721.3d](https://yawgatog.com/resources/magic-rules/#R7213d)): "As an Omen spell
//! resolves, its controller shuffles it into its owner’s library instead of putting it into its
//! owner’s graveyard as it resolves."

use vellum_engine::Zone;
use vellum_engine::card::FaceIx;
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

use crate::{names, props};

/// Its Omen is Skimming Strike, "Tap up to one target creature. Draw a card."
const DRAGON: &str = names::DIRGUR_ISLAND_DRAGON;
const COUNTER: &str = names::COUNTERSPELL;

const OMEN: Scenario = Scenario::setup()
    .hand(P0, &[DRAGON])
    .battlefield(P0, &[names::ISLAND; 2])
    .library(P0, &[names::FOREST]);

pub const SCENARIOS: &[Scenario] = &[
    OMEN.titled("An Omen that resolves is shuffled into its owner's library")
        .battlefield(P1, &[props::VANILLA.card])
        .actions(&[
            ME.casts_face(DRAGON, FaceIx::BACK),
            ME.target_count(1),
            Resolve,
            THEM.tapped(props::VANILLA.card, 1),
            ME.has(Zone::Hand, names::FOREST, 1),
            ME.has(Zone::Library, DRAGON, 1),
            ME.has(Zone::Graveyard, DRAGON, 0),
        ]),
    OMEN.titled("An Omen that is countered goes to its owner's graveyard")
        .interaction(&[COUNTER])
        .battlefield(P1, &[props::VANILLA.card, names::ISLAND, names::ISLAND])
        .hand(P1, &[COUNTER])
        .actions(&[
            ME.casts_face(DRAGON, FaceIx::BACK),
            ME.target_count(1),
            THEM.casts(COUNTER),
            ME.has(Zone::Graveyard, DRAGON, 1),
            ME.has(Zone::Library, DRAGON, 0),
            ME.has(Zone::Library, names::FOREST, 1),
        ]),
    OMEN.titled("An Omen whose only target is illegal goes to its owner's graveyard")
        .interaction(&[names::LIGHTNING_BOLT])
        .battlefield(P1, &[props::VANILLA.card, names::MOUNTAIN])
        .hand(P1, &[names::LIGHTNING_BOLT])
        .actions(&[
            ME.casts_face(DRAGON, FaceIx::BACK),
            ME.target_count(1),
            THEM.casts(names::LIGHTNING_BOLT),
            THEM.targets(props::VANILLA.card),
            Resolve,
            ME.has(Zone::Graveyard, DRAGON, 1),
            ME.has(Zone::Library, names::FOREST, 1),
        ]),
    // The copy's controller shuffles the library it was put in, and it ceases to exist there
    // ([CR 704.5e](https://yawgatog.com/resources/magic-rules/#R7045e)): "If a copy of a spell
    // is in a zone other than the stack, it ceases to exist."
    OMEN.titled("A copy of an Omen adds no card to a library, and the Omen itself does")
        .interaction(&[names::FORK])
        .battlefield(P1, &[props::VANILLA.card, names::MOUNTAIN, names::MOUNTAIN])
        .hand(P1, &[names::FORK])
        .library(P1, &[names::PLAINS, names::PLAINS])
        .actions(&[
            ME.casts_face(DRAGON, FaceIx::BACK),
            ME.target_count(1),
            THEM.casts(names::FORK),
            Resolve,
            Resolve,
            THEM.has(Zone::Hand, names::PLAINS, 1),
            THEM.has_cards(Zone::Library, 1),
            THEM.has_cards(Zone::Graveyard, 1),
            ME.has(Zone::Library, DRAGON, 1),
            ME.has(Zone::Graveyard, DRAGON, 0),
        ]),
];
