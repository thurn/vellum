//! "With toxic" and "total toxic value"
//! ([CR 702.164b](https://yawgatog.com/resources/magic-rules/#R702164b)).

use vellum_card::CounterKind;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Counters, P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const HATCHERY: &str = names::GOLIATH_HATCHERY;
const NURSE: &str = names::PLAGUE_NURSE;
const DEVOTION: &str = names::COMPLEAT_DEVOTION;
/// A creature with toxic 1.
const TOXIC: &str = names::BLOATED_CONTAMINATOR;
const BEARS: &str = props::GREEN_CREATURE.card;

/// Three poison counters, which make a player corrupted.
const CORRUPTED: &[Counters] = &[Counters {
    kind: CounterKind::Poison,
    count: 3,
}];

const TOTALS: &[Scenario] = &[
    // "The \"total toxic value\" of a creature is usually just the number after the word toxic on
    // that creature. However, if a creature has gained multiple instances of toxic, the total
    // toxic value of that creature is the sum of those numbers." And "The creature isn't chosen
    // until the corrupted ability resolves."
    Scenario::new("Goliath Hatchery counts toxic that a creature gained in response")
        .interaction(&[NURSE, TOXIC])
        .at(2, P1, TurnStep::End)
        .battlefield(
            P0,
            &[
                HATCHERY,
                NURSE,
                TOXIC,
                names::FOREST,
                names::FOREST,
                names::FOREST,
            ],
        )
        .library(P0, &[names::ISLAND; 5])
        .player_counters(P1, CORRUPTED)
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            stack(1),
            ME.activates(NURSE, 1),
            stack(2),
            Resolve,
            Resolve,
            ME.picks(TOXIC),
            // Two cards, and the card of the draw step that follows.
            ME.has_cards(Zone::Hand, 3),
        ]),
    Scenario::new("Goliath Hatchery draws nothing for a creature without toxic")
        .interaction(&[NURSE])
        .at(2, P1, TurnStep::End)
        .battlefield(P0, &[HATCHERY, NURSE, BEARS])
        .library(P0, &[names::ISLAND; 5])
        .player_counters(P1, CORRUPTED)
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            stack(1),
            Resolve,
            ME.picks(BEARS),
            // The card of the draw step that follows.
            ME.has_cards(Zone::Hand, 1),
        ]),
];

/// "Each other creature you control with toxic gains toxic 1": a creature without toxic gains
/// none, and the Nurse itself none.
const GAINS: &[Scenario] = &[Scenario::new(
    "Plague Nurse gives toxic only to its controller's other creatures with toxic",
)
.interaction(&[TOXIC])
.battlefield(
    P0,
    &[
        NURSE,
        TOXIC,
        BEARS,
        names::FOREST,
        names::FOREST,
        names::FOREST,
    ],
)
.actions(&[
    ME.activates(NURSE, 1),
    Resolve,
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(NURSE),
    ME.attacks_with(BEARS),
    ME.done_attacking(),
    advance_to(1, TurnStep::EndOfCombat),
    THEM.player_counters(CounterKind::Poison, 2),
])];

/// "If that creature has toxic" is read as the spell resolves, of the abilities the creature has
/// then.
const DRAWS: &[Scenario] = &[
    Scenario::new("Compleat Devotion draws a card for a creature with toxic")
        .interaction(&[TOXIC])
        .battlefield(P0, &[TOXIC, names::PLAINS, names::PLAINS])
        .hand(P0, &[DEVOTION])
        .actions(&[
            ME.casts(DEVOTION),
            Resolve,
            ME.pt(TOXIC, 6, 6),
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("Compleat Devotion draws nothing for a creature that lost its toxic")
        .interaction(&[TOXIC, names::KASMINAS_TRANSMUTATION])
        .battlefield(
            P0,
            &[
                TOXIC,
                names::PLAINS,
                names::PLAINS,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .hand(P0, &[DEVOTION, names::KASMINAS_TRANSMUTATION])
        .actions(&[
            ME.casts(names::KASMINAS_TRANSMUTATION),
            Resolve,
            ME.casts(DEVOTION),
            Resolve,
            ME.pt(TOXIC, 3, 3),
            ME.has_cards(Zone::Hand, 0),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(HATCHERY, TOTALS), (NURSE, GAINS), (DEVOTION, DRAWS)];
