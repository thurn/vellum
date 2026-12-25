//! Role tokens ([CR 303.7](https://yawgatog.com/resources/magic-rules/#R3037)).

use vellum_engine::Zone;
use vellum_engine::card::FaceIx;
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, stack};

use crate::{names, props};

const RAGE: &str = names::MONSTROUS_RAGE;
const MONSTER: &str = "Monster";
const VANILLA: &str = props::VANILLA.card;
const KNIGHT: &str = names::BESOTTED_KNIGHT;
const ROYAL: &str = "Royal";
const BOLT: &str = names::LIGHTNING_BOLT;
const NATURALIZE: &str = names::NATURALIZE;

/// A Role is created attached to the creature without targeting it, and a later Role of the same
/// player on that creature puts the earlier one into the graveyard, while another player's Role
/// stays ([CR 303.7a](https://yawgatog.com/resources/magic-rules/#R3037a)): "If a permanent has
/// more than one Role controlled by the same player attached to it, each of those Roles except
/// the one with the most recent timestamp is put into its owner's graveyard."
pub const SCENARIOS: &[Scenario] = &[
    Scenario::new("A second Role of the same player puts the first into the graveyard")
        .hand(P0, &[RAGE, RAGE])
        .battlefield(P0, &[VANILLA, names::MOUNTAIN, names::MOUNTAIN])
        .actions(&[
            ME.casts(RAGE),
            Resolve,
            // 2/1, +2/+0 until end of turn and +1/+1 from the Monster Role.
            ME.pt(VANILLA, 5, 2),
            ME.controls(MONSTER, 1),
            ME.casts(RAGE),
            Resolve,
            ME.pt(VANILLA, 7, 2),
            ME.controls(MONSTER, 1),
            ME.has_cards(Zone::Graveyard, 2),
        ]),
    // Player 1 answers player 0's Rage with their own, and both resolve.
    Scenario::new("Roles of two players on one creature both stay")
        .hand(P0, &[RAGE])
        .battlefield(P0, &[VANILLA, names::MOUNTAIN])
        .hand(P1, &[RAGE])
        .battlefield(P1, &[names::MOUNTAIN])
        .actions(&[
            ME.casts(RAGE),
            THEM.casts(RAGE),
            Resolve,
            ME.pt(VANILLA, 8, 3),
            ME.controls(MONSTER, 1),
            THEM.controls(MONSTER, 1),
        ]),
];

/// Two Roles a player creates on one creature at once, as Parallel Lives makes them: the player
/// keeps one, as Monstrous Rage's rulings say, and the other goes to the graveyard. The two are
/// identical, so the engine asks nothing.
pub const DOUBLED: &[Scenario] =
    &[
        Scenario::new("Of two Roles created at once on a creature, the player keeps one")
            .hand(P0, &[RAGE])
            .battlefield(P0, &[VANILLA, names::PARALLEL_LIVES, names::MOUNTAIN])
            .interaction(&[names::PARALLEL_LIVES])
            .actions(&[
                ME.casts(RAGE),
                Resolve,
                ME.pt(VANILLA, 5, 2),
                ME.controls(MONSTER, 1),
            ]),
    ];

/// Player 0 gives their 2/1 a Royal Role with Besotted Knight's Adventure, and player 1 holds
/// `spell` and the lands to cast it and pay for ward.
const fn royal(name: &'static str, spell: &'static [&'static str]) -> Scenario {
    Scenario::new(name)
        .hand(P0, &[KNIGHT])
        .battlefield(P0, &[VANILLA, names::PLAINS])
        .hand(P1, spell)
        .battlefield(P1, &[names::MOUNTAIN, names::FOREST, names::FOREST])
}

/// A Royal Role gives its creature ward {1}
/// ([CR 111.10m](https://yawgatog.com/resources/magic-rules/#R11110m)): "Enchanted creature gets
/// +1/+1 and has ward {1}." The creature has the ward, not the Role.
pub const ROYAL_ROLES: &[Scenario] = &[
    royal("An unpaid ward of a Royal Role counters the spell", &[BOLT])
        .interaction(&[BOLT])
        .actions(&[
            ME.casts_face(KNIGHT, FaceIx::BACK),
            Resolve,
            ME.pt(VANILLA, 3, 2),
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets(VANILLA),
            Resolve,
            THEM.no(),
            stack(0),
            ME.controls(VANILLA, 1),
        ]),
    royal(
        "Paying the ward of a Royal Role lets the spell resolve",
        &[BOLT],
    )
    .interaction(&[BOLT])
    .actions(&[
        ME.casts_face(KNIGHT, FaceIx::BACK),
        Resolve,
        ME.passes(),
        THEM.casts(BOLT),
        THEM.targets(VANILLA),
        Resolve,
        THEM.yes(),
        Resolve,
        ME.controls(VANILLA, 0),
    ]),
    royal(
        "A spell that targets the Royal Role meets no ward",
        &[NATURALIZE],
    )
    .interaction(&[NATURALIZE])
    .actions(&[
        ME.casts_face(KNIGHT, FaceIx::BACK),
        Resolve,
        ME.passes(),
        THEM.casts(NATURALIZE),
        stack(0),
        ME.controls(ROYAL, 0),
        ME.pt(VANILLA, 2, 1),
    ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::MONSTROUS_RAGE, SCENARIOS),
    (names::MONSTROUS_RAGE, DOUBLED),
    (KNIGHT, ROYAL_ROLES),
];
