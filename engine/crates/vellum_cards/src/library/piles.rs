//! Cards revealed or looked at on top of a library, and what is done with all of them: any number
//! put onto the battlefield and the rest into the graveyard (Genesis Wave), or two piles of which
//! an opponent chooses one (Curator of Destinies). See [CR 700.3a]: "Each of the affected objects
//! must be put into exactly one of those piles, unless the effect specifies otherwise."
//!
//! [CR 700.3a]: https://yawgatog.com/resources/magic-rules/#R7003a

use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{Action, P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM};

use crate::names;

const WAVE: &str = names::GENESIS_WAVE;
const CURATOR: &str = names::CURATOR_OF_DESTINIES;
const FACT: &str = names::FACT_OR_FICTION;
const BEARS: &str = names::GRIZZLY_BEARS;
const GIANT: &str = names::HILL_GIANT;
/// A card that is no permanent.
const SPELL: &str = crate::props::INSTANT.card;

/// `player` chooses the face-down pile.
pub(in crate::library) const fn takes_face_down(player: Player) -> Action {
    player.answers(DecisionKind::Mode, Pick::Number { n: 0 })
}

/// `player` chooses the face-up pile.
pub(in crate::library) const fn takes_face_up(player: Player) -> Action {
    player.answers(DecisionKind::Mode, Pick::Number { n: 1 })
}

const FORESTS: Scenario = Scenario::new("forests").battlefield(P0, &[names::FOREST; 6]);

/// X is 3, so the Hill Giant can't be chosen, and the Bears that can be are left out in the
/// second scenario.
pub const WAVES: &[Scenario] = &[
    FORESTS
        .titled("Genesis Wave puts permanent cards of at most X onto the battlefield")
        .hand(P0, &[WAVE])
        .library(P0, &[BEARS, GIANT, names::ISLAND, SPELL])
        .actions(&[
            ME.casts(WAVE),
            ME.x(3),
            Resolve,
            ME.picks_up_to(BEARS),
            ME.picks_up_to(names::ISLAND),
            ME.controls(BEARS, 1),
            ME.controls(names::ISLAND, 1),
            ME.has(Zone::Graveyard, GIANT, 1),
            ME.has(Zone::Graveyard, WAVE, 1),
            ME.has_cards(Zone::Graveyard, 2),
            ME.library_top(&[SPELL]),
        ]),
    FORESTS
        .titled("Genesis Wave can put no card onto the battlefield")
        .hand(P0, &[WAVE])
        .library(P0, &[BEARS, SPELL, names::ISLAND, GIANT])
        .actions(&[
            ME.casts(WAVE),
            ME.x(3),
            Resolve,
            ME.done_picking(),
            ME.controls(BEARS, 0),
            ME.has_cards(Zone::Graveyard, 4),
            ME.library_top(&[GIANT]),
        ]),
];

/// An Aura with nothing to enchant stays in the library
/// ([CR 303.4g](https://yawgatog.com/resources/magic-rules/#R3034g)): "If an Aura is entering the
/// battlefield and there is no legal object or player for it to enchant, the Aura remains in its
/// current zone, unless that zone is the stack." It was revealed and not put onto the
/// battlefield, so Genesis Wave puts it into the graveyard with the rest.
pub const WAVE_AURA: Scenario = FORESTS
    .titled("Genesis Wave puts an Aura that can enchant nothing into the graveyard")
    .hand(P0, &[WAVE])
    .library(P0, &[names::PACIFISM, SPELL, names::ISLAND, GIANT])
    .actions(&[
        ME.casts(WAVE),
        ME.x(3),
        Resolve,
        ME.picks_up_to(names::PACIFISM),
        ME.picks_up_to(names::ISLAND),
        ME.controls(names::ISLAND, 1),
        ME.has(Zone::Graveyard, names::PACIFISM, 1),
        ME.has_cards(Zone::Graveyard, 3),
        ME.library_top(&[GIANT]),
    ]);

/// Six Islands and a Curator to cast, over five cards to separate and one below them.
const ISLANDS: Scenario = Scenario::new("islands")
    .battlefield(P0, &[names::ISLAND; 6])
    .hand(P0, &[CURATOR])
    .library(
        P0,
        &[
            BEARS,
            SPELL,
            names::PLAINS,
            GIANT,
            names::SWAMP,
            names::FOREST,
        ],
    );

/// The pile chosen goes to the hand and the other to the graveyard, whichever lies face down. A
/// pile can hold no cards ([CR 700.3d](https://yawgatog.com/resources/magic-rules/#R7003d)): "A
/// pile can contain zero or more objects."
pub const CURATORS: &[Scenario] = &[
    ISLANDS
        .titled("Curator of Destinies' face-down pile goes to the hand when it is chosen")
        .actions(&[
            ME.casts(CURATOR),
            Resolve,
            Resolve,
            ME.picks_up_to(SPELL),
            ME.picks_up_to(GIANT),
            ME.done_picking(),
            takes_face_down(THEM),
            ME.has(Zone::Hand, SPELL, 1),
            ME.has(Zone::Hand, GIANT, 1),
            ME.has_cards(Zone::Hand, 2),
            ME.has_cards(Zone::Graveyard, 3),
            ME.library_top(&[names::FOREST]),
        ]),
    ISLANDS
        .titled("Curator of Destinies' face-up pile goes to the hand when it is chosen")
        .actions(&[
            ME.casts(CURATOR),
            Resolve,
            Resolve,
            ME.picks_up_to(SPELL),
            ME.picks_up_to(GIANT),
            ME.done_picking(),
            takes_face_up(THEM),
            ME.has(Zone::Graveyard, SPELL, 1),
            ME.has(Zone::Graveyard, GIANT, 1),
            ME.has_cards(Zone::Graveyard, 2),
            ME.has_cards(Zone::Hand, 3),
        ]),
    ISLANDS
        .titled("Curator of Destinies' face-down pile can be empty")
        .actions(&[
            ME.casts(CURATOR),
            Resolve,
            Resolve,
            ME.done_picking(),
            takes_face_down(THEM),
            ME.has_cards(Zone::Hand, 0),
            ME.has_cards(Zone::Graveyard, 5),
        ]),
    ISLANDS
        .titled("Curator of Destinies separates a library of two cards, all face down")
        .library(P0, &[BEARS, SPELL])
        .actions(&[
            ME.casts(CURATOR),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            ME.picks_up_to(SPELL),
            takes_face_up(THEM),
            ME.has_cards(Zone::Hand, 0),
            ME.has_cards(Zone::Graveyard, 2),
        ]),
];

/// The opponent divides only the five revealed cards. The caster chooses which pile to keep.
const FACTS: &[Scenario] = &[
    Scenario::new("Fact or Fiction shows both piles of revealed cards")
        .battlefield(P0, &[names::ISLAND; 4])
        .hand(P0, &[FACT, names::MOUNTAIN])
        .hand(P1, &[names::FOREST])
        .library(
            P0,
            &[
                BEARS,
                SPELL,
                names::PLAINS,
                GIANT,
                names::SWAMP,
                names::FOREST,
            ],
        )
        .actions(&[
            ME.casts(FACT),
            Resolve,
            THEM.picks_up_to(BEARS),
            THEM.picks_up_to(SPELL),
            THEM.done_picking(),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            ME.has(Zone::Hand, BEARS, 1),
            ME.has(Zone::Hand, SPELL, 1),
            ME.has_cards(Zone::Hand, 3),
            ME.has_cards(Zone::Graveyard, 4),
            ME.library_top(&[names::FOREST]),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(WAVE, WAVES), (CURATOR, CURATORS), (FACT, FACTS)];
