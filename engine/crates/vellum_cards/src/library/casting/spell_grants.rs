//! Rules-library scenarios for what a card gives the spells a player casts: improvise for the
//! next spell alone ([CR 611.2f](https://yawgatog.com/resources/magic-rules/#R6112f)), and
//! emerge for every creature spell
//! ([CR 702.119a](https://yawgatog.com/resources/magic-rules/#R702119a)), with the cast trigger
//! of the card that gives it.

use vellum_engine::Zone;
use vellum_engine::card::{Castings, FaceIx};
use vellum_scenario::{Action, Assertion, P0, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

use crate::{names, props};

const ARCHWAY: &str = names::ARCHWAY_OF_INNOVATION;
const HERIGAST: &str = names::HERIGAST_ERUPTING_NULLKITE;
const DIVINATION: &str = names::DIVINATION;
const BOLT: &str = names::LIGHTNING_BOLT;
const BEARS: &str = names::GRIZZLY_BEARS;
const GIANT: &str = names::HILL_GIANT;
/// An artifact creature with no mana ability.
const ARTIFACT: &str = props::COLORLESS_CREATURE.card;

/// Whether the player may cast the Divination in their hand now.
const fn may_divine(available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: P0,
        zone: Zone::Hand,
        card: DIVINATION,
        available,
    })
}

/// A cast of Hill Giant for the emerge another permanent gives it.
const EMERGES: Action = Action::Cast {
    player: P0,
    card: GIANT,
    face: FaceIx::FRONT,
    costs: Castings::NONE.with_emerge(),
};

/// The next spell has improvise: artifacts pay its generic mana.
pub const NEXT_SPELL_IMPROVISE: &[Scenario] = &[
    Scenario::new("Archway of Innovation lets artifacts pay for the next spell")
        .interaction(&[DIVINATION])
        .battlefield(
            P0,
            &[ARCHWAY, names::ISLAND, names::ISLAND, ARTIFACT, ARTIFACT],
        )
        .hand(P0, &[DIVINATION])
        .library(P0, &[names::ISLAND; 5])
        .actions(&[
            ME.activates(ARCHWAY, 2),
            Resolve,
            ME.casts(DIVINATION),
            ME.tapped(ARTIFACT, 2),
            ME.tapped(names::ISLAND, 2),
            Resolve,
            ME.has(Zone::Hand, names::ISLAND, 2),
        ]),
    Scenario::new("The spell after the next one has no improvise")
        .interaction(&[DIVINATION, BOLT])
        .battlefield(
            P0,
            &[
                ARCHWAY,
                names::ISLAND,
                names::ISLAND,
                names::MOUNTAIN,
                ARTIFACT,
                ARTIFACT,
            ],
        )
        .hand(P0, &[BOLT, DIVINATION])
        .actions(&[
            ME.activates(ARCHWAY, 2),
            Resolve,
            // Lightning Bolt has no generic mana, and still is the next spell.
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            may_divine(false),
            ME.tapped(ARTIFACT, 0),
        ]),
];

/// Creature spells have emerge, with their mana cost as the emerge cost.
pub const GRANTED_EMERGE: &[Scenario] = &[
    // Hill Giant is {3}{R}, and Grizzly Bears' mana value of 2 leaves {1}{R}.
    Scenario::new("Hill Giant emerges by sacrificing Grizzly Bears under Herigast")
        .interaction(&[GIANT])
        .battlefield(P0, &[HERIGAST, BEARS, names::MOUNTAIN, names::MOUNTAIN])
        .hand(P0, &[GIANT])
        .actions(&[
            EMERGES,
            ME.picks(BEARS),
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.tapped(names::MOUNTAIN, 2),
            Resolve,
            ME.controls(GIANT, 1),
        ]),
    // Herigast's mana value of 9 leaves {R}.
    Scenario::new("Herigast is sacrificed for the emerge it gives")
        .interaction(&[GIANT])
        .battlefield(P0, &[HERIGAST, names::MOUNTAIN])
        .hand(P0, &[GIANT])
        .actions(&[
            EMERGES,
            ME.has(Zone::Graveyard, HERIGAST, 1),
            ME.tapped(names::MOUNTAIN, 1),
            Resolve,
            ME.controls(GIANT, 1),
        ]),
    Scenario::new("Herigast's cast trigger draws three with an empty hand")
        .battlefield(P0, &[names::MOUNTAIN; 9])
        .hand(P0, &[HERIGAST])
        .library(P0, &[names::ISLAND; 5])
        .actions(&[
            ME.casts(HERIGAST),
            Resolve,
            ME.yes(),
            ME.has_cards(Zone::Hand, 3),
            Resolve,
            ME.controls(HERIGAST, 1),
        ]),
];

/// The scenarios for each card that gives spells such an ability.
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(ARCHWAY, NEXT_SPELL_IMPROVISE), (HERIGAST, GRANTED_EMERGE)];
