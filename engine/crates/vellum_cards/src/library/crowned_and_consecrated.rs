//! Static abilities that ask about a player ([CR 611.3a]): hexproof while its controller is the
//! monarch, protection from the player chosen as it entered, and a size that counts the defending
//! player's lands while it attacks. Then a copy that keeps its own color ([CR 707.9c]), and a land
//! that no other Aura can enchant ([CR 303.4]).
//!
//! [CR 303.4]: https://yawgatog.com/resources/magic-rules/#R3034
//! [CR 611.3a]: https://yawgatog.com/resources/magic-rules/#R6113a
//! [CR 707.9c]: https://yawgatog.com/resources/magic-rules/#R7079c

use vellum_card::{Colors, PlayerDesignation};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use super::multiplayer::{ADELINE, POD, REKI, URZA, attacks};
use crate::{names, props};

const REGENT: &str = names::DAWNGLADE_REGENT;
const NEMESIS: &str = names::TRUE_NAME_NEMESIS;
const LIEGE: &str = names::GAEAS_LIEGE;
const DOPPELGANGER: &str = names::VESUVAN_DOPPELGANGER;
const CONSECRATE: &str = names::CONSECRATE_LAND;
/// "{3}{R}, {T}, Sacrifice Denethor: Target player becomes the monarch. Denethor deals 3 damage to
/// any target."
const DENETHOR: &str = names::DENETHOR_STONE_SEER;
const BOLT: &str = names::LIGHTNING_BOLT;
const GROWTH: &str = names::WILD_GROWTH;
const RAIN: &str = names::STONE_RAIN;
const FOREST: &str = names::FOREST;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
/// A green 2/2.
const BEARS: &str = props::GREEN_CREATURE.card;
/// A 2/1 of another color.
const VANILLA: &str = props::VANILLA.card;
const TO_DRAW: &[&str] = &[ISLAND; 5];

/// The hexproof goes with the crown: the opponent's Bolt has only the players to target until
/// Denethor makes that opponent the monarch.
const HEXPROOF_WHILE_CROWNED: &[Scenario] =
    &[
        Scenario::new("Dawnglade Regent's hexproof ends as another player becomes the monarch")
            .interaction(&[BOLT, DENETHOR])
            .hand(P0, &[REGENT])
            .battlefield(
                P0,
                &[
                    FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, BEARS,
                ],
            )
            .hand(P1, &[BOLT, BOLT])
            .battlefield(
                P1,
                &[
                    DENETHOR, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
                ],
            )
            .actions(&[
                ME.casts(REGENT),
                Resolve,
                Resolve,
                ME.designation(PlayerDesignation::Monarch, true),
                ME.passes(),
                THEM.casts(BOLT),
                // Both players and Denethor.
                THEM.deciding(DecisionKind::Target, 3),
                THEM.targets_player(ME),
                Resolve,
                ME.life(17),
                ME.passes(),
                THEM.activates(DENETHOR, 1),
                THEM.targets_player(THEM),
                THEM.targets_player(ME),
                Resolve,
                THEM.designation(PlayerDesignation::Monarch, true),
                ME.passes(),
                THEM.casts(BOLT),
                // Both players and both of my creatures.
                THEM.deciding(DecisionKind::Target, 4),
                THEM.targets(BEARS),
                ME.has(Zone::Graveyard, BEARS, 1),
            ]),
    ];

/// See CR 702.16k: only what the chosen player controls is kept away from it.
const PROTECTED_FROM_ONE_PLAYER: &[Scenario] = &[
    Scenario::new("True-Name Nemesis can't be blocked by the chosen player's creatures")
        .library(P0, TO_DRAW)
        .library(P1, TO_DRAW)
        .hand(P0, &[NEMESIS])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(NEMESIS),
            Resolve,
            ME.chooses_player(THEM),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.done_attacking(),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(NEMESIS),
            advance_to(3, TurnStep::PostcombatMain),
            THEM.life(17),
        ]),
    POD.titled("True-Name Nemesis has protection from the chosen opponent and not from the other")
        .interaction(&[BOLT, ADELINE, URZA, REKI])
        .hand(P0, &[NEMESIS])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
        .hand(P1, &[BOLT])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P2, &[BOLT])
        .battlefield(P2, &[MOUNTAIN])
        .actions(&[
            ME.casts(NEMESIS),
            Resolve,
            ME.chooses_player(THEM),
            THEM.casts(BOLT),
            // The three players and no creature.
            THEM.deciding(DecisionKind::Target, 3),
            THEM.targets_player(ME),
            Player(P2).casts(BOLT),
            Player(P2).deciding(DecisionKind::Target, 4),
            Player(P2).targets(NEMESIS),
            Resolve,
            ME.has(Zone::Graveyard, NEMESIS, 1),
        ]),
];

/// "The defending player" is the one that this creature attacks (see CR 508.5a).
const SIZED_BY_THE_DEFENDER: &[Scenario] = &[
    Scenario::new("Gaea's Liege counts the defending player's Forests only while it attacks")
        .battlefield(P0, &[LIEGE, FOREST, FOREST, FOREST])
        .battlefield(P1, &[FOREST, ISLAND])
        .actions(&[
            ME.pt(LIEGE, 3, 3),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(LIEGE),
            advance_to(1, TurnStep::DeclareAttackers),
            ME.pt(LIEGE, 1, 1),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(19),
            ME.pt(LIEGE, 3, 3),
        ]),
    POD.titled("Gaea's Liege counts the Forests of the opponent it attacks and no other")
        .interaction(&[ADELINE, URZA, REKI])
        .battlefield(P0, &[LIEGE, FOREST, FOREST, FOREST])
        .battlefield(P1, &[FOREST])
        .battlefield(P2, &[FOREST, FOREST])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(LIEGE),
            attacks(ME, Player(P2)),
            advance_to(1, TurnStep::DeclareAttackers),
            ME.pt(LIEGE, 2, 2),
        ]),
    Scenario::new("a land Gaea's Liege made a Forest is one until the Liege leaves")
        .interaction(&[BOLT])
        .hand(P0, &[BOLT, BOLT])
        .battlefield(P0, &[LIEGE, FOREST, FOREST, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[ISLAND])
        .actions(&[
            ME.pt(LIEGE, 2, 2),
            ME.activates(LIEGE, 1),
            ME.targets(ISLAND),
            Resolve,
            THEM.has_subtype(ISLAND, vellum_card::Subtype::Forest, true),
            THEM.has_subtype(ISLAND, vellum_card::Subtype::Island, false),
            ME.casts(BOLT),
            ME.targets(LIEGE),
            Resolve,
            ME.has(Zone::Graveyard, LIEGE, 1),
            THEM.has_subtype(ISLAND, vellum_card::Subtype::Forest, false),
            THEM.has_subtype(ISLAND, vellum_card::Subtype::Island, true),
        ]),
];

/// It stays blue as it enters as a copy, and as the ability it gave itself makes it another one.
const KEEPS_ITS_COLOR: &[Scenario] =
    &[
        Scenario::new("Vesuvan Doppelganger stays blue through each creature it becomes")
            .library(P0, TO_DRAW)
            .library(P1, TO_DRAW)
            .hand(P0, &[DOPPELGANGER])
            .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
            .battlefield(P1, &[BEARS, VANILLA])
            .actions(&[
                ME.casts(DOPPELGANGER),
                Resolve,
                ME.picks_up_to(BEARS),
                ME.pt(BEARS, 2, 2),
                ME.colored(Zone::Battlefield, BEARS, Colors::BLUE),
                THEM.colored(Zone::Battlefield, BEARS, Colors::GREEN),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.done_attacking(),
                advance_to(2, TurnStep::End),
                THEM.passes(),
                ME.targets(VANILLA),
                Resolve,
                ME.yes(),
                ME.controls(BEARS, 0),
                ME.pt(VANILLA, 2, 1),
                ME.colored(Zone::Battlefield, VANILLA, Colors::BLUE),
            ]),
    ];

/// See CR 303.4c: an Aura enchanting what "other applicable effects" don't let it enchant is put
/// into its owner's graveyard.
const ENCHANTED_ALONE: &[Scenario] = &[
    Scenario::new("Consecrate Land removes the Aura that was there and keeps the land")
        .interaction(&[GROWTH, RAIN])
        .hand(P0, &[GROWTH, CONSECRATE, RAIN])
        .battlefield(
            P0,
            &[FOREST, PLAINS, ISLAND, MOUNTAIN, MOUNTAIN, MOUNTAIN, FOREST],
        )
        .actions(&[
            ME.casts(GROWTH),
            ME.targets(ISLAND),
            Resolve,
            ME.has(Zone::Battlefield, GROWTH, 1),
            ME.casts(CONSECRATE),
            ME.targets(ISLAND),
            Resolve,
            ME.has(Zone::Graveyard, GROWTH, 1),
            ME.has(Zone::Battlefield, CONSECRATE, 1),
            ME.casts(RAIN),
            ME.targets(ISLAND),
            Resolve,
            ME.controls(ISLAND, 1),
        ]),
    // Only the enchant ability says what an Aura spell can target (see CR 702.5a).
    Scenario::new("an Aura cast on a land with Consecrate Land doesn't stay on it")
        .interaction(&[GROWTH])
        .hand(P0, &[CONSECRATE, GROWTH])
        .battlefield(P0, &[PLAINS, FOREST, ISLAND])
        .actions(&[
            ME.casts(CONSECRATE),
            ME.targets(ISLAND),
            Resolve,
            ME.casts(GROWTH),
            ME.targets(ISLAND),
            Resolve,
            ME.has(Zone::Graveyard, GROWTH, 1),
            ME.has(Zone::Battlefield, CONSECRATE, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (REGENT, HEXPROOF_WHILE_CROWNED),
    (NEMESIS, PROTECTED_FROM_ONE_PLAYER),
    (LIEGE, SIZED_BY_THE_DEFENDER),
    (DOPPELGANGER, KEEPS_ITS_COLOR),
    (CONSECRATE, ENCHANTED_ALONE),
];
