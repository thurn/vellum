//! Companions with a condition on the whole starting deck, odd and even mana values, and mana that
//! can't be spent to pay generic mana costs ([CR 106.6]): "Some spells or abilities that produce
//! mana restrict how that mana can be spent".
//!
//! [CR 106.6]: https://yawgatog.com/resources/magic-rules/#R1066

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::names;

const JEGANTHA: &str = names::JEGANTHA_THE_WELLSPRING;
const OBOSH: &str = names::OBOSH_THE_PREYPIERCER;
const GYRUDA: &str = names::GYRUDA_DOOM_OF_DEPTHS;
const YORION: &str = names::YORION_SKY_NOMAD;

/// "This mana can't be spent to pay generic mana costs."
const NO_GENERIC: &[Scenario] = &[
    Scenario::new("Jegantha's mana pays one mana of each color")
        .interaction(&[names::SLIVER_QUEEN])
        .battlefield(P0, &[JEGANTHA])
        .hand(P0, &[names::SLIVER_QUEEN])
        .actions(&[
            ME.casts(names::SLIVER_QUEEN),
            ME.tapped(JEGANTHA, 1),
            Resolve,
            ME.controls(names::SLIVER_QUEEN, 1),
        ]),
    Scenario::new("Lands pay the generic mana beside Jegantha's")
        .interaction(&[names::DIVINATION])
        .battlefield(P0, &[JEGANTHA, names::PLAINS, names::PLAINS])
        .hand(P0, &[names::DIVINATION])
        .library(P0, &[names::SWAMP; 3])
        .actions(&[
            ME.casts(names::DIVINATION),
            ME.tapped(JEGANTHA, 1),
            ME.tapped(names::PLAINS, 2),
            Resolve,
            ME.has(Zone::Hand, names::SWAMP, 2),
        ]),
    Scenario::new("Jegantha's mana pays no generic mana")
        .interaction(&[names::DIVINATION, names::LIGHTNING_HELIX])
        .battlefield(P0, &[JEGANTHA, names::PLAINS])
        .hand(P0, &[names::DIVINATION, names::LIGHTNING_HELIX])
        .actions(&[
            // Passing, Lightning Helix and the two mana abilities. Divination's {2} is more than
            // the Plains pays.
            ME.deciding(DecisionKind::Priority, 4),
            ME.activates(JEGANTHA, 1),
            ME.tapped(JEGANTHA, 1),
            ME.deciding(DecisionKind::Priority, 2),
            ME.casts(names::LIGHTNING_HELIX),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            ME.tapped(names::PLAINS, 0),
        ]),
];

/// "If a source you control with an odd mana value would deal damage": 1 and 5 are odd, and 2 is
/// not.
const ODD_SOURCES: &[Scenario] = &[
    Scenario::new("Obosh doubles the damage of a spell with an odd mana value alone")
        .interaction(&[names::LIGHTNING_BOLT, names::LIGHTNING_HELIX])
        .battlefield(
            P0,
            &[OBOSH, names::MOUNTAIN, names::MOUNTAIN, names::PLAINS],
        )
        .hand(P0, &[names::LIGHTNING_BOLT, names::LIGHTNING_HELIX])
        .actions(&[
            ME.casts(names::LIGHTNING_BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(14),
            ME.casts(names::LIGHTNING_HELIX),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(11),
        ]),
    Scenario::new("Obosh is revealed from a deck of odd mana values and lands")
        .interaction(&[names::LIGHTNING_BOLT])
        .sideboard(P0, &[OBOSH])
        .companion(P0, OBOSH)
        .battlefield(P0, &[names::MOUNTAIN; 3])
        .library(P0, &[names::LIGHTNING_BOLT, names::MOUNTAIN])
        .actions(&[ME.takes_companion(), ME.has(Zone::Hand, OBOSH, 1)]),
];

/// The creature card chosen has an even mana value, from any player's milled cards, and enters
/// under the control of Gyruda's controller.
const EVEN_CREATURES: &[Scenario] = &[Scenario::new(
    "Gyruda takes a creature card with an even mana value that an opponent milled",
)
.interaction(&[names::SLIVER_QUEEN])
.battlefield(P0, &[names::SWAMP; 6])
.hand(P0, &[GYRUDA])
.library(
    P0,
    &[
        names::SERRA_ANGEL,
        names::GRIZZLY_BEARS,
        names::SWAMP,
        names::SWAMP,
        names::SWAMP,
    ],
)
.library(
    P1,
    &[
        names::SLIVER_QUEEN,
        names::SERRA_ANGEL,
        names::SWAMP,
        names::MEMNITE,
        names::SWAMP,
    ],
)
.actions(&[
    ME.casts(GYRUDA),
    Resolve,
    Resolve,
    ME.picks(names::MEMNITE),
    ME.controls(names::MEMNITE, 1),
    ME.has(Zone::Graveyard, names::GRIZZLY_BEARS, 1),
    THEM.has(Zone::Graveyard, names::SLIVER_QUEEN, 1),
])];

/// "At least twenty cards more than the minimum deck size": 80 in a constructed game.
const LARGE_DECKS: &[Scenario] = &[
    Scenario::new("Yorion is revealed from a deck of eighty cards")
        .sideboard(P0, &[YORION])
        .companion(P0, YORION)
        .battlefield(P0, &[names::PLAINS; 3])
        .library(P0, &[names::PLAINS; 77])
        .actions(&[ME.takes_companion(), ME.has(Zone::Hand, YORION, 1)]),
    Scenario::new("Yorion returns what it exiled at the next end step")
        .interaction(&[names::WALL_OF_OMENS])
        .battlefield(
            P0,
            &[
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::WALL_OF_OMENS,
            ],
        )
        .hand(P0, &[YORION])
        .library(P0, &[names::SWAMP; 4])
        .actions(&[
            ME.casts(YORION),
            Resolve,
            Resolve,
            ME.picks_up_to(names::WALL_OF_OMENS),
            ME.has(Zone::Exile, names::WALL_OF_OMENS, 1),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.controls(names::WALL_OF_OMENS, 1),
            Resolve,
            ME.has(Zone::Hand, names::SWAMP, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (JEGANTHA, NO_GENERIC),
    (OBOSH, ODD_SOURCES),
    (GYRUDA, EVEN_CREATURES),
    (YORION, LARGE_DECKS),
];
