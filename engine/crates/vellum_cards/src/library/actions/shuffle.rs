//! Shuffle ([CR 701.24](https://yawgatog.com/resources/magic-rules/#R70124)).

use vellum_engine::{Seat, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, wins};

use crate::{names, props};

const fn count(player: Seat, zone: Zone, count: u8) -> Action {
    Action::assert(Assertion::Count {
        player,
        zone,
        card: None,
        count,
    })
}

/// Cards shuffled into a library go to their owners' libraries
/// ([CR 400.3](https://yawgatog.com/resources/magic-rules/#R4003)): "If an object would go to
/// any library, graveyard, or hand other than its owner's, it goes to its owner's
/// corresponding zone." Each player's hand and graveyard join their own library: nine cards
/// for each, of which they draw seven. The spell that did it is in its owner's graveyard.
pub const SCENARIOS: &[Scenario] = &[
    Scenario::new("Each player's hand and graveyard are shuffled into their own library")
        .permanents(P0, &[Permanent::new(names::ISLAND); 3])
        .hand(P0, &[names::TIMETWISTER, names::PLAINS])
        .graveyard(P0, &[props::SORCERY.card])
        .library(P0, &[names::PLAINS; 7])
        .hand(P1, &[names::ISLAND])
        .graveyard(P1, &[props::INSTANT.card, props::SORCERY.card])
        .library(P1, &[names::ISLAND; 6])
        .actions(&[
            Action::cast(P0, names::TIMETWISTER),
            count(P0, Zone::Hand, 7),
            count(P0, Zone::Library, 2),
            count(P0, Zone::Graveyard, 1),
            count(P1, Zone::Hand, 7),
            count(P1, Zone::Library, 2),
            count(P1, Zone::Graveyard, 0),
        ]),
    // With empty graveyards, only the cards in hand are visibly moved into the libraries.
    Scenario::new("Timetwister with empty graveyards")
        .battlefield(P0, &[names::ISLAND; 3])
        .hand(P0, &[names::TIMETWISTER, names::PLAINS])
        .library(P0, &[names::PLAINS; 7])
        .hand(P1, &[names::ISLAND, names::ISLAND])
        .library(P1, &[names::ISLAND; 6])
        .actions(&[
            ME.casts(names::TIMETWISTER),
            ME.has_cards(Zone::Hand, 7),
            ME.has_cards(Zone::Library, 1),
            ME.has(Zone::Graveyard, names::TIMETWISTER, 1),
            ME.has_cards(Zone::Graveyard, 1),
            THEM.has_cards(Zone::Hand, 7),
            THEM.has_cards(Zone::Library, 1),
        ]),
];

/// `Effect::ShuffleTogether` and `Amount::ShuffledFor`: each player shuffles their hand and
/// owned permanents into their library together, draws their own count in turn order, privately
/// chooses any number of land cards to put onto the battlefield together, then exiles the spell.
pub const AURORA_SCENARIOS: &[Scenario] = &[
    // Basic flow: both players shuffle hand + owned permanents, draw their own counts, choose
    // lands privately (including submitting zero or multiple), put them onto the battlefield
    // together, and exile the spell.
    Scenario::new("The Great Aurora shuffles, draws each owner's count, puts lands, and exiles")
        .battlefield(P0, &[names::FOREST; 9])
        .hand(P0, &[names::THE_GREAT_AURORA])
        .library(P0, &[names::FOREST; 5])
        .battlefield(P1, &[names::MOUNTAIN])
        .hand(P1, &[names::MOUNTAIN])
        .library(P1, &[names::MOUNTAIN; 2])
        .actions(&[
            ME.casts(names::THE_GREAT_AURORA),
            ME.picks_up_to(names::FOREST),
            ME.done_picking(),
            THEM.picks_up_to(names::MOUNTAIN),
            THEM.done_picking(),
            ME.controls(names::FOREST, 1),
            ME.has_cards(Zone::Hand, 8),
            ME.has_cards(Zone::Library, 5),
            ME.has(Zone::Exile, names::THE_GREAT_AURORA, 1),
            THEM.controls(names::MOUNTAIN, 1),
            THEM.has_cards(Zone::Hand, 1),
            THEM.has_cards(Zone::Library, 2),
        ]),
    // No lands in hand: a player with only nonlands in hand can only submit zero.
    Scenario::new("The Great Aurora when a player draws no lands and submits zero")
        .battlefield(P0, &[names::FOREST; 9])
        .hand(P0, &[names::THE_GREAT_AURORA])
        .library(P0, &[names::FOREST; 2])
        .battlefield(P1, &[names::GRIZZLY_BEARS])
        .hand(P1, &[names::GRIZZLY_BEARS])
        .library(P1, &[names::GRIZZLY_BEARS; 2])
        .actions(&[
            ME.casts(names::THE_GREAT_AURORA),
            ME.done_picking(),
            ME.controls(names::FOREST, 0),
            ME.has_cards(Zone::Hand, 9),
            THEM.controls(names::GRIZZLY_BEARS, 0),
            THEM.has_cards(Zone::Hand, 2),
            THEM.has_cards(Zone::Library, 2),
            ME.has(Zone::Exile, names::THE_GREAT_AURORA, 1),
        ]),
    // Tokens count toward their owner's draw count, then cease to exist before the shuffle so
    // none can be drawn.
    Scenario::new("The Great Aurora counts tokens then ceases them before drawing")
        .interaction(&[names::RAISE_THE_ALARM])
        .battlefield(
            P0,
            &[
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .hand(P0, &[names::RAISE_THE_ALARM, names::THE_GREAT_AURORA])
        .library(P0, &[names::FOREST; 4])
        .library(P1, &[names::ISLAND; 2])
        .actions(&[
            ME.casts(names::RAISE_THE_ALARM),
            // P0 owns 11 lands + 2 Soldier tokens = 13 permanents; 11 real cards + 4 in library = 15.
            ME.casts(names::THE_GREAT_AURORA),
            ME.done_picking(),
            ME.has_cards(Zone::Hand, 13),
            ME.has_cards(Zone::Library, 2),
            ME.has(Zone::Exile, names::THE_GREAT_AURORA, 1),
        ]),
    // Drawing too many cards: tokens count toward the draw, cease to exist, and leave too few
    // cards in the library so that player loses when state-based actions check.
    Scenario::new("The Great Aurora loses a player who draws past an empty library")
        .interaction(&[names::RAISE_THE_ALARM])
        .battlefield(
            P0,
            &[
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .hand(P0, &[names::RAISE_THE_ALARM, names::THE_GREAT_AURORA])
        .library(P1, &[names::ISLAND; 2])
        .actions(&[
            ME.casts(names::RAISE_THE_ALARM),
            // P0 owns 11 lands + 2 tokens = 13, but only 11 real cards enter the library.
            ME.casts(names::THE_GREAT_AURORA),
            ME.done_picking(),
            wins(THEM),
        ]),
    // Stolen permanent: a permanent controlled by one player and owned by another goes to its
    // owner's library and counts for its owner, not its controller.
    Scenario::new("The Great Aurora counts a stolen permanent for its owner")
        .interaction(&[names::THREATEN])
        .battlefield(
            P0,
            &[
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .hand(P0, &[names::THREATEN, names::THE_GREAT_AURORA])
        .library(P0, &[names::FOREST; 2])
        .battlefield(P1, &[names::GRIZZLY_BEARS])
        .library(P1, &[names::GRIZZLY_BEARS; 2])
        .actions(&[
            ME.casts(names::THREATEN),
            ME.casts(names::THE_GREAT_AURORA),
            ME.done_picking(),
            // P0 owned 12 lands (not the stolen Bears); P1 owned the stolen Bears (count 1).
            ME.has_cards(Zone::Hand, 12),
            ME.has_cards(Zone::Library, 2),
            THEM.has_cards(Zone::Hand, 1),
            THEM.has_cards(Zone::Library, 2),
        ]),
    // Shared library: both players shuffle into the one shared library, shuffle it once, and
    // draw their own counts in turn order.
    Scenario::new("The Great Aurora with two players sharing a library")
        .battlefield(P0, &[names::FOREST; 9])
        .hand(P0, &[names::THE_GREAT_AURORA])
        .battlefield(P1, &[names::ISLAND; 2])
        .shared_library(&[names::PLAINS; 5])
        .actions(&[
            ME.casts(names::THE_GREAT_AURORA),
            ME.done_picking(),
            THEM.done_picking(),
            ME.has_cards(Zone::Hand, 9),
            THEM.has_cards(Zone::Hand, 2),
            ME.has_cards(Zone::Library, 5),
            ME.has(Zone::Exile, names::THE_GREAT_AURORA, 1),
        ]),
    // Simultaneous departures: Thragtusk leaves with all other permanents and its leaves-the-
    // battlefield trigger resolves after The Great Aurora finishes, leaving its Beast token.
    Scenario::new("The Great Aurora triggers leaves-the-battlefield after resolving")
        .interaction(&[names::THRAGTUSK])
        .battlefield(
            P0,
            &[
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::THRAGTUSK,
            ],
        )
        .hand(P0, &[names::THE_GREAT_AURORA])
        .library(P0, &[names::FOREST; 2])
        .library(P1, &[names::ISLAND; 2])
        .actions(&[
            ME.casts(names::THE_GREAT_AURORA),
            ME.done_picking(),
            Resolve,
            ME.has_cards(Zone::Hand, 10),
            ME.has(Zone::Exile, names::THE_GREAT_AURORA, 1),
            ME.controls("Beast Token", 1),
        ]),
    // Replacement effects redirecting a permanent away from the library are tested in the crate's
    // `shuffle_together` tests, since both XMage and Forge count the exiled permanent.
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::TIMETWISTER, SCENARIOS),
    (names::THE_GREAT_AURORA, AURORA_SCENARIOS),
];
