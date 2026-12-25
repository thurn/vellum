//! Targets compared with a number the ability reads from the game
//! ([`vellum_card::StatValue::Amount`]): "with lesser mana value" than the creature it triggered
//! on, "with mana value equal to the number of coin counters on this artifact", and "other than
//! that creature" ([`vellum_card::TargetSpec::other_than_that`]).

use vellum_card::{Castings, FaceIx};
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, stack};

use crate::names;

const CLEMENT: &str = names::CLEMENT_THE_WORRYWORT;
const SAVIOR: &str = names::JACKDAW_SAVIOR;
const WELL: &str = names::WISHING_WELL;
const RECRUIT: &str = names::PAWPATCH_RECRUIT;
const BOLT: &str = names::LIGHTNING_BOLT;
const EMERGENCE: &str = names::SQUIRMING_EMERGENCE;
/// Mana value 2.
const BEARS: &str = names::GRIZZLY_BEARS;
/// Mana value 5, with flying.
const ANGEL: &str = names::SERRA_ANGEL;

/// Casts `card`, which the resolving ability offers.
const fn offered(card: &'static str) -> Action {
    ME.answers(
        DecisionKind::CastOffer,
        Pick::Cast {
            card,
            face: FaceIx::FRONT,
            costs: Castings::NONE,
        },
    )
}

/// Clement has mana value 3, so of a creature with mana value 2 and one with 5 it may return the
/// first.
const ENTERED: &[Scenario] =
    &[
        Scenario::new("Clement returns a creature with lesser mana value than his own")
            .interaction(&[ANGEL])
            .hand(P0, &[CLEMENT])
            .battlefield(
                P0,
                &[names::ISLAND, names::FOREST, names::FOREST, BEARS, ANGEL],
            )
            .actions(&[
                ME.casts(CLEMENT),
                Resolve,
                ME.target_count(1),
                Resolve,
                ME.has(Zone::Hand, BEARS, 1),
                ME.controls(ANGEL, 1),
                ME.controls(CLEMENT, 1),
            ]),
    ];

/// The creature has left the battlefield when the ability triggers, so its mana value there is
/// read. A ruling of 2024-07-26: "Use the mana value of that creature as it last existed on the
/// battlefield to determine which creature cards in your graveyard are legal targets for that
/// ability."
const DIED: &[Scenario] =
    &[
        Scenario::new("Jackdaw Savior returns a creature card with lesser mana value as it dies")
            .interaction(&[BOLT, ANGEL])
            .hand(P0, &[BOLT])
            .battlefield(P0, &[names::MOUNTAIN, SAVIOR])
            .graveyard(P0, &[BEARS, ANGEL])
            .actions(&[
                ME.casts(BOLT),
                ME.targets(SAVIOR),
                Resolve,
                Resolve,
                ME.controls(BEARS, 1),
                ME.has(Zone::Graveyard, ANGEL, 1),
                ME.has(Zone::Graveyard, SAVIOR, 1),
            ]),
    ];

/// One counter allows a card with mana value 1, still once the artifact has left.
const COUNTED: &[Scenario] = &[
    Scenario::new("Wishing Well casts a spell with mana value equal to its coin counters")
        .interaction(&[BOLT, names::DIVINATION])
        .battlefield(P0, &[WELL])
        .graveyard(P0, &[BOLT, names::DIVINATION])
        .actions(&[
            ME.activates(WELL, 0),
            Resolve,
            ME.counters(WELL, CounterKind::Coin, 1),
            Resolve,
            offered(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            ME.has(Zone::Exile, BOLT, 1),
            ME.has(Zone::Graveyard, names::DIVINATION, 1),
        ]),
    Scenario::new("Wishing Well destroyed in response still had one coin counter")
        .interaction(&[BOLT, names::DIVINATION, names::SHATTER])
        .battlefield(P0, &[WELL, names::MOUNTAIN, names::MOUNTAIN])
        .hand(P0, &[names::SHATTER])
        .graveyard(P0, &[BOLT, names::DIVINATION])
        .actions(&[
            ME.activates(WELL, 0),
            Resolve,
            ME.casts(names::SHATTER),
            Resolve,
            ME.has(Zone::Graveyard, WELL, 1),
            Resolve,
            offered(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
        ]),
    Scenario::new("Wishing Well destroyed before it gets a coin counter casts nothing")
        .interaction(&[BOLT, names::SHATTER])
        .permanents(P0, &[Permanent::new(WELL).counters(CounterKind::Coin, 1)])
        .battlefield(P0, &[names::MOUNTAIN, names::MOUNTAIN])
        .hand(P0, &[names::SHATTER])
        .graveyard(P0, &[BOLT])
        .actions(&[
            ME.activates(WELL, 0),
            ME.casts(names::SHATTER),
            Resolve,
            Resolve,
            stack(0),
            ME.has(Zone::Graveyard, BOLT, 1),
        ]),
    Scenario::new("Wishing Well with two coin counters casts a spell with mana value 3")
        .interaction(&[BOLT, names::DIVINATION])
        .permanents(P0, &[Permanent::new(WELL).counters(CounterKind::Coin, 2)])
        .graveyard(P0, &[BOLT, names::DIVINATION])
        .library(P0, &[names::ISLAND, names::ISLAND, names::ISLAND])
        .actions(&[
            ME.activates(WELL, 0),
            Resolve,
            Resolve,
            offered(names::DIVINATION),
            Resolve,
            ME.has_cards(Zone::Hand, 2),
            ME.has(Zone::Exile, names::DIVINATION, 1),
            ME.has(Zone::Graveyard, BOLT, 1),
        ]),
];

/// The creature that became the target is no legal target itself.
const OTHER: &[Scenario] =
    &[
        Scenario::new("Pawpatch Recruit puts a counter on another creature than the one targeted")
            .interaction(&[BOLT])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[RECRUIT, BEARS])
            .battlefield(P1, &[names::MOUNTAIN])
            .hand(P1, &[BOLT])
            .actions(&[
                THEM.casts(BOLT),
                THEM.targets(BEARS),
                Resolve,
                ME.counters(RECRUIT, CounterKind::PlusOne, 1),
                Resolve,
                ME.has(Zone::Graveyard, BEARS, 1),
            ]),
    ];

/// Squirming Emergence's "nonland permanent card in your graveyard with mana value less than
/// or equal to the number of permanent cards in your graveyard". The count is read as the
/// target is chosen and again as the spell resolves ([CR 608.2b]).
///
/// [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
const PERMANENT_CARDS: &[Scenario] = &[
    // Serra Angel counts itself: four Forests and it make five, its mana value.
    Scenario::new("Squirming Emergence's target counts itself among your permanent cards")
        .battlefield(P0, &[names::SWAMP, names::FOREST, names::FOREST])
        .hand(P0, &[EMERGENCE])
        .graveyard(
            P0,
            &[
                ANGEL,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
            ],
        )
        .actions(&[ME.casts(EMERGENCE), Resolve, ME.controls(ANGEL, 1)]),
    // Instant cards are not permanent cards, so there are four, one short of the Angel.
    Scenario::new("Squirming Emergence does not count instant cards")
        .interaction(&[BOLT])
        .battlefield(P0, &[names::SWAMP, names::FOREST, names::FOREST])
        .hand(P0, &[EMERGENCE])
        .graveyard(
            P0,
            &[ANGEL, BEARS, names::FOREST, names::FOREST, BOLT, BOLT],
        )
        .actions(&[
            ME.casts(EMERGENCE),
            Resolve,
            ME.controls(BEARS, 1),
            ME.has(Zone::Graveyard, ANGEL, 1),
        ]),
    // Scavenging Ooze exiles a Forest in response, so four permanent cards are left and the
    // Angel is no legal target any more.
    Scenario::new("Squirming Emergence's target is illegal once the count falls")
        .interaction(&[names::SCAVENGING_OOZE])
        .battlefield(P0, &[names::SWAMP, names::FOREST, names::FOREST])
        .hand(P0, &[EMERGENCE])
        .graveyard(
            P0,
            &[
                ANGEL,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
            ],
        )
        .battlefield(P1, &[names::SCAVENGING_OOZE, names::FOREST])
        .actions(&[
            ME.casts(EMERGENCE),
            THEM.activates(names::SCAVENGING_OOZE, 0),
            THEM.targets(names::FOREST),
            Resolve,
            ME.has(Zone::Graveyard, ANGEL, 1),
            ME.controls(ANGEL, 0),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (CLEMENT, ENTERED),
    (SAVIOR, DIED),
    (WELL, COUNTED),
    (RECRUIT, OTHER),
    (EMERGENCE, PERMANENT_CARDS),
];
