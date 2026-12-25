//! Compleated ([CR 702.150a]): "If this permanent would enter with one or more loyalty counters
//! on it and the player who cast it chose to pay life for any part of its cost represented by
//! Phyrexian mana symbols, it instead enters the battlefield with that many loyalty counters minus
//! two for each of those mana symbols." And the hybrid Phyrexian symbols ([CR 107.4f]) and other
//! clauses of the planeswalkers that have it.
//!
//! [CR 107.4f]: https://yawgatog.com/resources/magic-rules/#R1074f
//! [CR 702.150a]: https://yawgatog.com/resources/magic-rules/#R702150a

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Counters, P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

const LUKKA: &str = names::LUKKA_BOUND_TO_RUIN;
const NAHIRI: &str = names::NAHIRI_THE_UNFORGIVING;
const NISSA: &str = names::NISSA_ASCENDED_ANIMIST;
const VRASKA: &str = names::VRASKA_BETRAYALS_STING;
const IMPERSONATOR: &str = names::CLEVER_IMPERSONATOR;
const FOREST: &str = names::FOREST;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;
/// A 2/2 for {1}{G}.
const BEARS: &str = props::GREEN_CREATURE.card;
const FLIER: &str = props::FLIER.card;

/// Pays `n` of the cost's Phyrexian symbols with life.
const fn with_life(n: u64) -> Action {
    ME.answers(DecisionKind::Mode, Pick::Number { n })
}

const PAID_FOR_NISSA: &[Scenario] = &[
    Scenario::new("Nissa enters with four fewer loyalty counters for two symbols paid with life")
        .battlefield(P0, &[FOREST; 5])
        .hand(P0, &[NISSA])
        .actions(&[
            ME.casts(NISSA),
            ME.life(16),
            Resolve,
            ME.has_loyalty(NISSA, 3),
        ]),
    Scenario::new("Nissa enters with two fewer loyalty counters for one symbol paid with life")
        .battlefield(P0, &[FOREST; 6])
        .hand(P0, &[NISSA])
        .actions(&[
            ME.casts(NISSA),
            with_life(1),
            ME.life(18),
            Resolve,
            ME.has_loyalty(NISSA, 5),
        ]),
    Scenario::new("Nissa enters with all her loyalty when no life is paid")
        .battlefield(P0, &[FOREST; 7])
        .hand(P0, &[NISSA])
        .actions(&[
            ME.casts(NISSA),
            with_life(0),
            Resolve,
            ME.life(20),
            ME.has_loyalty(NISSA, 7),
        ]),
    // The copy was not cast with a Phyrexian symbol, whatever was paid for the original.
    Scenario::new("A copy of Nissa cast for mana alone enters with all her loyalty")
        .interaction(&[IMPERSONATOR])
        .battlefield(P0, &[names::ISLAND; 4])
        .battlefield(P1, &[NISSA])
        .hand(P0, &[IMPERSONATOR])
        .actions(&[
            ME.casts(IMPERSONATOR),
            Resolve,
            ME.picks_up_to(NISSA),
            ME.has_loyalty(NISSA, 7),
        ]),
];

const PAID_FOR_VRASKA: &[Scenario] =
    &[
        Scenario::new("Vraska enters with two fewer loyalty counters for a symbol paid with life")
            .battlefield(P0, &[SWAMP; 5])
            .hand(P0, &[VRASKA])
            .actions(&[
                ME.casts(VRASKA),
                ME.life(18),
                Resolve,
                ME.has_loyalty(VRASKA, 4),
            ]),
    ];

const PAID_FOR_LUKKA: &[Scenario] = &[
    Scenario::new("Lukka's hybrid Phyrexian symbol is paid with 2 life")
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, FOREST])
        .hand(P0, &[LUKKA])
        .actions(&[
            ME.casts(LUKKA),
            ME.life(18),
            Resolve,
            ME.has_loyalty(LUKKA, 3),
        ]),
    Scenario::new("Lukka's hybrid Phyrexian symbol is paid with red mana")
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, FOREST])
        .hand(P0, &[LUKKA])
        .actions(&[
            ME.casts(LUKKA),
            with_life(0),
            Resolve,
            ME.life(20),
            ME.has_loyalty(LUKKA, 5),
        ]),
    Scenario::new("Lukka's hybrid Phyrexian symbol is paid with green mana")
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, MOUNTAIN])
        .hand(P0, &[LUKKA])
        .actions(&[
            ME.casts(LUKKA),
            with_life(0),
            Resolve,
            ME.life(20),
            ME.has_loyalty(LUKKA, 5),
        ]),
    // The mana is made as the ability resolves, since a loyalty ability is no mana ability (see
    // CR 605.1a).
    Scenario::new("Lukka's mana casts a creature spell")
        .battlefield(P0, &[LUKKA])
        .hand(P0, &[BEARS])
        .actions(&[
            ME.activates(LUKKA, 1),
            Resolve,
            ME.casts(BEARS),
            Resolve,
            ME.controls(BEARS, 1),
        ]),
    Scenario::new("Lukka's red mana is not spent on an instant")
        .interaction(&[names::LIGHTNING_BOLT])
        .battlefield(P0, &[LUKKA, MOUNTAIN])
        .hand(P0, &[names::LIGHTNING_BOLT])
        .actions(&[
            ME.activates(LUKKA, 1),
            Resolve,
            ME.casts(names::LIGHTNING_BOLT),
            ME.targets_player(THEM),
            ME.tapped(MOUNTAIN, 1),
            Resolve,
            THEM.life(17),
        ]),
];

const PAID_FOR_NAHIRI: &[Scenario] = &[
    Scenario::new("Nahiri's hybrid Phyrexian symbol is paid with 2 life")
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, PLAINS])
        .hand(P0, &[NAHIRI])
        .actions(&[
            ME.casts(NAHIRI),
            ME.life(18),
            Resolve,
            ME.has_loyalty(NAHIRI, 3),
        ]),
    // The Bears could attack Nahiri, but only attacking the player obeys the requirement (see
    // CR 508.1d), so nobody asks what they attack. The other creature may stay at home.
    Scenario::new("Nahiri makes a creature attack a player and not a planeswalker")
        .battlefield(P0, &[NAHIRI])
        .battlefield(P1, &[BEARS, FLIER])
        .library(P0, &[PLAINS, PLAINS])
        .library(P1, &[PLAINS, PLAINS])
        .actions(&[
            ME.activates(NAHIRI, 1),
            ME.target_count(1),
            ME.targets(BEARS),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(BEARS),
            THEM.done_attacking(),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(18),
            ME.has_loyalty(NAHIRI, 6),
        ]),
    Scenario::new("Nahiri's hasty copy is exiled at the next end step")
        .battlefield(P0, &[NAHIRI])
        .graveyard(P0, &[BEARS])
        .actions(&[
            ME.activates(NAHIRI, 3),
            Resolve,
            ME.has(Zone::Exile, BEARS, 1),
            ME.controls(BEARS, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.controls(BEARS, 0),
        ]),
];

/// Vraska's last ability brings a player to nine poison counters, and does nothing to one who has
/// more.
const POISON: &[Scenario] =
    &[
        Scenario::new("Vraska gives a player with four poison counters five more")
            .permanents(
                P0,
                &[Permanent::new(VRASKA).counters(CounterKind::Loyalty, 9)],
            )
            .player_counters(
                P1,
                &[Counters {
                    kind: CounterKind::Poison,
                    count: 4,
                }],
            )
            .actions(&[
                ME.activates(VRASKA, 3),
                ME.targets_player(THEM),
                Resolve,
                THEM.player_counters(CounterKind::Poison, 9),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (NISSA, PAID_FOR_NISSA),
    (VRASKA, PAID_FOR_VRASKA),
    (VRASKA, POISON),
    (LUKKA, PAID_FOR_LUKKA),
    (NAHIRI, PAID_FOR_NAHIRI),
];
