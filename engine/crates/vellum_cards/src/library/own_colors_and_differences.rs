//! Hexproof from each creature's own colors, and the difference between two numbers whichever is
//! greater ([CR 702.11d], [CR 107.1b]).
//!
//! [CR 702.11d]: https://yawgatog.com/resources/magic-rules/#R70211d
//! [CR 107.1b]: https://yawgatog.com/resources/magic-rules/#R1071b

use vellum_engine::card::Colors;
use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

use crate::{names, props};

const TAM: &str = names::TAM_MINDFUL_FIRST_YEAR;
const DORAN: &str = names::DORAN_BESIEGED_BY_TIME;
const SPRY: &str = names::SPRY_AND_MIGHTY;
const BASHER: &str = names::PRISMABASHER;
const BEARS: &str = props::GREEN_CREATURE.card;
const LIONS: &str = names::SAVANNAH_LIONS;
const GIANT: &str = names::AIR_ELEMENTAL;
/// A -1/3 creature.
const RUMBLER: &str = names::CHAR_RUMBLER;
const GROWTH: &str = names::GIANT_GROWTH;
const BOLT: &str = names::LIGHTNING_BOLT;
const LACE: &str = names::MOONLACE;
const FOREST: &str = names::FOREST;
const MOUNTAIN: &str = names::MOUNTAIN;
const ISLAND: &str = names::ISLAND;

/// "Each other creature you control has hexproof from each of its colors."
const OWN_COLORS: &[Scenario] = &[
    Scenario::new("Tam's green creature can't be the target of an opponent's green spell")
        .interaction(&[GROWTH])
        .battlefield(P0, &[TAM, BEARS])
        .battlefield(P1, &[FOREST])
        .hand(P1, &[GROWTH])
        .actions(&[
            ME.passes(),
            // Its only legal target is Tam, who is green but not one of the other creatures.
            THEM.casts(GROWTH),
            Resolve,
            ME.pt(TAM, 5, 5),
            ME.pt(BEARS, 2, 2),
        ]),
    Scenario::new("Tam's green creature can be the target of an opponent's red spell")
        .interaction(&[BOLT])
        .battlefield(P0, &[TAM, BEARS])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets(BEARS),
            Resolve,
            ME.controls(BEARS, 0),
        ]),
    Scenario::new("a creature that becomes red in response has hexproof from the red spell")
        .interaction(&[BOLT])
        .battlefield(P0, &[TAM, BEARS])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets(BEARS),
            ME.activates(TAM, 1),
            ME.targets(BEARS),
            Resolve,
            ME.colored(Zone::Battlefield, BEARS, Colors::ALL),
            Resolve,
            ME.controls(BEARS, 1),
        ]),
    Scenario::new("a creature that becomes colorless in response is still a legal target")
        .interaction(&[BOLT, LACE])
        .battlefield(P0, &[TAM, BEARS, ISLAND])
        .hand(P0, &[LACE])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets(BEARS),
            ME.casts(LACE),
            ME.targets(BEARS),
            Resolve,
            Resolve,
            ME.controls(BEARS, 0),
        ]),
    Scenario::new("a green creature that became colorless loses its hexproof from green")
        .interaction(&[GROWTH, LACE])
        .battlefield(P0, &[TAM, BEARS, ISLAND])
        .hand(P0, &[LACE])
        .battlefield(P1, &[FOREST])
        .hand(P1, &[GROWTH])
        .actions(&[
            ME.casts(LACE),
            ME.targets(BEARS),
            Resolve,
            ME.passes(),
            THEM.casts(GROWTH),
            THEM.targets(BEARS),
            Resolve,
            ME.pt(BEARS, 5, 5),
        ]),
];

/// "It gets +X/+X until end of turn, where X is the difference between its power and toughness", and
/// "each creature spell you cast with toughness greater than its power costs {1} less to cast."
const OWN_STATS: &[Scenario] = &[
    Scenario::new("Doran finds the difference for a power greater than the toughness")
        .interaction(&[LIONS])
        .battlefield(P0, &[DORAN, LIONS])
        .actions(&[
            ME.attacks_with(LIONS),
            ME.done_attacking(),
            Resolve,
            ME.pt(LIONS, 3, 2),
        ]),
    Scenario::new("Doran finds the difference from a negative power")
        .interaction(&[RUMBLER])
        .battlefield(P0, &[DORAN, RUMBLER])
        .actions(&[
            ME.attacks_with(RUMBLER),
            ME.done_attacking(),
            Resolve,
            ME.pt(RUMBLER, 3, 7),
        ]),
    Scenario::new("Doran gives nothing to a creature whose power and toughness are equal")
        .battlefield(P0, &[DORAN, BEARS])
        .actions(&[
            ME.attacks_with(BEARS),
            ME.done_attacking(),
            Resolve,
            ME.pt(BEARS, 2, 2),
        ]),
    Scenario::new("a creature spell with a negative power costs one less with Doran")
        .interaction(&[RUMBLER])
        .battlefield(P0, &[DORAN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[RUMBLER])
        .actions(&[ME.casts(RUMBLER), Resolve, ME.controls(RUMBLER, 1)]),
    Scenario::new(
        "a creature spell with equal power and toughness costs its full price with Doran",
    )
    .battlefield(P0, &[DORAN, FOREST, FOREST])
    .hand(P0, &[BEARS])
    .actions(&[
        ME.casts(BEARS),
        Resolve,
        ME.controls(BEARS, 1),
        ME.tapped(FOREST, 2),
    ]),
];

/// "Choose exactly two creatures you control. You draw X cards and the chosen creatures get +X/+X
/// ..., where X is the difference between the chosen creatures' powers."
const CHOSEN_POWERS: &[Scenario] = &[
    Scenario::new("Spry and Mighty finds the difference before the draw and the bonus")
        .interaction(&[GIANT])
        .battlefield(P0, &[BEARS, GIANT, FOREST, FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[SPRY])
        .library(P0, &[ISLAND; 4])
        .actions(&[
            ME.casts(SPRY),
            Resolve,
            ME.has_cards(Zone::Hand, 2),
            ME.pt(BEARS, 4, 4),
            ME.pt(GIANT, 6, 6),
        ]),
    Scenario::new("Spry and Mighty finds the difference from a negative power")
        .interaction(&[RUMBLER])
        .battlefield(
            P0,
            &[BEARS, RUMBLER, FOREST, FOREST, FOREST, FOREST, FOREST],
        )
        .hand(P0, &[SPRY])
        .library(P0, &[ISLAND; 4])
        .actions(&[
            ME.casts(SPRY),
            Resolve,
            ME.has_cards(Zone::Hand, 3),
            ME.pt(BEARS, 5, 5),
            ME.pt(RUMBLER, 2, 6),
        ]),
    Scenario::new("Spry and Mighty does nothing for a player with one creature")
        .interaction(&[GIANT])
        .battlefield(P0, &[GIANT, FOREST, FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[SPRY])
        .library(P0, &[ISLAND; 4])
        .actions(&[
            ME.casts(SPRY),
            Resolve,
            ME.has_cards(Zone::Hand, 0),
            ME.pt(GIANT, 4, 4),
        ]),
];

/// "Up to X target creatures you control get +X/+X ..., where X is the number of colors among
/// permanents you control."
const COLORS_COUNTED_AGAIN: &[Scenario] =
    &[
        Scenario::new("Prismabasher counts the colors for its targets, and again for its bonus")
            .interaction(&[BOLT, LIONS])
            .battlefield(
                P0,
                &[LIONS, BEARS, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST],
            )
            .hand(P0, &[BASHER])
            .battlefield(P1, &[MOUNTAIN])
            .hand(P1, &[BOLT])
            .actions(&[
                ME.casts(BASHER),
                Resolve,
                // None, one or two.
                ME.deciding(DecisionKind::TargetCount, 3),
                ME.target_count(2),
                ME.targets(LIONS),
                ME.targets(BEARS),
                THEM.casts(BOLT),
                THEM.targets(LIONS),
                // The trigger resolves next, with nothing left for a player to do.
                Resolve,
                // White went with the Lions.
                ME.pt(BEARS, 3, 3),
                ME.pt(BASHER, 6, 6),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (TAM, OWN_COLORS),
    (DORAN, OWN_STATS),
    (SPRY, CHOSEN_POWERS),
    (BASHER, COLORS_COUNTED_AGAIN),
];
