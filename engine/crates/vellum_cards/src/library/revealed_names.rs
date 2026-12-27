//! A name chosen among the cards opponents reveal as a permanent enters
//! ([`vellum_card::Rewrite::NameFromHands`]) and the spells it stops ([CR 614.1c]), and a color
//! chosen as a permanent enters that a cast trigger reads ([CR 603.2], [CR 601.2i]).
//!
//! [CR 614.1c]: https://yawgatog.com/resources/magic-rules/#R6141c
//! [CR 603.2]: https://yawgatog.com/resources/magic-rules/#R6032
//! [CR 601.2i]: https://yawgatog.com/resources/magic-rules/#R6012i

use vellum_engine::card::{Colors, FaceIx};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::names;

const ARBITER: &str = names::ALHAMMARRET_HIGH_ARBITER;
const RING: &str = names::PRISM_RING;
const BOLT: &str = names::LIGHTNING_BOLT;
const BEARS: &str = names::GRIZZLY_BEARS;
const GIANT: &str = names::BONECRUSHER_GIANT;
/// An instant that is red and white: "Lightning Helix deals 3 damage to any target and you gain
/// 3 life."
const HELIX: &str = names::LIGHTNING_HELIX;
/// "Copy target instant or sorcery spell. You may choose new targets for the copy." It is blue.
const TWINCAST: &str = names::TWINCAST;
/// "Exile target creature you control, then return that card to the battlefield under your
/// control."
const CLOUDSHIFT: &str = names::CLOUDSHIFT;
/// "Enchant creature. You control enchanted creature."
const STEAL: &str = names::CONTROL_MAGIC;
/// Fire is a red instant that costs {1}{R}, and Ice a blue one that costs {1}{U}.
const FIRE_ICE: &str = names::FIRE_ICE;
const ISLAND: &str = names::ISLAND;
const PLAINS: &str = names::PLAINS;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;

/// Player 0 can cast Alhammarret, and either player any one-mana red spell.
const ARBITER_SETUP: Scenario = Scenario::setup()
    .battlefield(
        P0,
        &[
            ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, MOUNTAIN,
        ],
    )
    .battlefield(P1, &[MOUNTAIN, FOREST])
    .library(P0, &[ISLAND; 3])
    .library(P1, &[ISLAND; 3]);

/// "As Alhammarret enters, each opponent reveals their hand. You choose the name of a nonland
/// card revealed this way. Your opponents can't cast spells with the chosen name."
pub const REVEALED: &[Scenario] = &[
    // Player 0's own Bolt stays castable: only opponents are stopped.
    ARBITER_SETUP
        .titled("Alhammarret stops an opponent casting the revealed card it names, and not you")
        .interaction(&[BOLT])
        .hand(P0, &[ARBITER, BOLT])
        .hand(P1, &[BOLT, BOLT, BEARS, FOREST])
        .actions(&[
            ME.casts(ARBITER),
            Resolve,
            // The two Bolts are one choice, and the land is none.
            ME.deciding(DecisionKind::ChooseObject, 2),
            ME.picks(BOLT),
            ME.controls(ARBITER, 1),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            advance_to(2, TurnStep::PrecombatMain),
            // They may pass, play either land or cast the Bears.
            THEM.deciding(DecisionKind::Priority, 4),
            THEM.casts(BEARS),
            Resolve,
            THEM.controls(BEARS, 1),
            THEM.has(Zone::Hand, BOLT, 2),
        ]),
    // "If your opponents have no nonland cards in their hands, you can't choose a card name."
    ARBITER_SETUP
        .titled("Alhammarret names nothing where only lands are revealed")
        .interaction(&[BOLT])
        .hand(P0, &[ARBITER])
        .hand(P1, &[FOREST, MOUNTAIN])
        .library(P1, &[BOLT, ISLAND])
        .actions(&[
            ME.casts(ARBITER),
            Resolve,
            ME.controls(ARBITER, 1),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            Resolve,
            ME.life(17),
        ]),
    // It returns as a new object, which remembers no name and chooses again.
    ARBITER_SETUP
        .titled("Alhammarret chooses a name anew as it returns from exile")
        .interaction(&[BOLT, CLOUDSHIFT])
        .battlefield(
            P0,
            &[
                ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, PLAINS,
            ],
        )
        .hand(P0, &[ARBITER, CLOUDSHIFT])
        .hand(P1, &[BOLT, BEARS])
        .actions(&[
            ME.casts(ARBITER),
            Resolve,
            ME.picks(BOLT),
            ME.casts(CLOUDSHIFT),
            Resolve,
            ME.picks(BEARS),
            advance_to(2, TurnStep::PrecombatMain),
            // They may pass, play the Island drawn or cast Bolt, and not the Bears.
            THEM.deciding(DecisionKind::Priority, 3),
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            Resolve,
            ME.life(17),
        ]),
    // "Your opponents" are those of the player who controls it now.
    ARBITER_SETUP
        .titled("A stolen Alhammarret stops the opponents of its new controller")
        .interaction(&[BOLT, STEAL])
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND, ISLAND, MOUNTAIN])
        .hand(P0, &[ARBITER, ISLAND])
        .library(P0, &[BOLT, ISLAND])
        .hand(P1, &[BOLT, STEAL])
        .actions(&[
            ME.casts(ARBITER),
            Resolve,
            ME.picks(BOLT),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(STEAL),
            Resolve,
            THEM.controls(ARBITER, 1),
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            Resolve,
            ME.life(17),
            advance_to(3, TurnStep::PrecombatMain),
            // Player 0 may pass or play the Island, and not cast the Bolt drawn.
            ME.deciding(DecisionKind::Priority, 2),
        ]),
    // The name is compared with the face being cast. A card in a hand has only the name of its
    // creature, so its Adventure is not stopped.
    ARBITER_SETUP
        .titled("Alhammarret naming Bonecrusher Giant leaves its Adventure castable")
        .interaction(&[GIANT, BOLT])
        .battlefield(P1, &[MOUNTAIN; 3])
        .hand(P0, &[ARBITER])
        .hand(P1, &[GIANT, BOLT])
        .actions(&[
            ME.casts(ARBITER),
            Resolve,
            ME.picks(GIANT),
            advance_to(2, TurnStep::PrecombatMain),
            // They may pass, play the Island drawn, cast Bolt or cast Stomp.
            THEM.deciding(DecisionKind::Priority, 4),
            THEM.casts_face(GIANT, FaceIx::BACK),
            THEM.targets_player(ME),
            Resolve,
            ME.life(18),
        ]),
    // A split card in a hand has two names, of which one is chosen.
    ARBITER_SETUP
        .titled("Alhammarret names one half of a revealed split card")
        .interaction(&[FIRE_ICE])
        .battlefield(P1, &[ISLAND, ISLAND, MOUNTAIN])
        .hand(P0, &[ARBITER])
        .hand(P1, &[FIRE_ICE, BEARS])
        .actions(&[
            ME.casts(ARBITER),
            Resolve,
            ME.picks(FIRE_ICE),
            ME.deciding(DecisionKind::ChooseObject, 2),
            ME.names("Fire"),
            advance_to(2, TurnStep::PrecombatMain),
            // They may pass, play the Island drawn or cast Ice.
            THEM.deciding(DecisionKind::Priority, 3),
            THEM.casts_face(FIRE_ICE, FaceIx::BACK),
            THEM.targets(ARBITER),
            Resolve,
            ME.tapped(ARBITER, 1),
        ]),
];

/// "As this artifact enters, choose a color. Whenever you cast a spell of the chosen color, you
/// gain 1 life."
pub const CHOSEN_COLOR: &[Scenario] = &[
    // The spell and Twincast are cast, and the copy is not. Only the spell is red.
    Scenario::setup()
        .titled("Prism Ring gains life for a spell cast and not for its copy")
        .interaction(&[BOLT, TWINCAST])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, ISLAND, ISLAND])
        .hand(P0, &[RING, BOLT, TWINCAST])
        .actions(&[
            ME.casts(RING),
            Resolve,
            ME.chooses_color(Colors::RED),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            ME.life(21),
            ME.casts(TWINCAST),
            Resolve,
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            THEM.life(14),
            ME.life(21),
        ]),
    // A red and white spell has each color, so each Ring triggers once.
    Scenario::setup()
        .titled("Two Prism Rings each gain life for a spell of both chosen colors")
        .interaction(&[HELIX, BOLT])
        .battlefield(
            P0,
            &[
                MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, PLAINS, PLAINS, PLAINS,
            ],
        )
        .hand(P0, &[RING, RING, HELIX, BOLT])
        .actions(&[
            ME.casts(RING),
            Resolve,
            ME.chooses_color(Colors::RED),
            ME.casts(RING),
            Resolve,
            ME.chooses_color(Colors::WHITE),
            // Only the red Ring hears Bolt.
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            ME.life(21),
            Resolve,
            ME.casts(HELIX),
            ME.targets_player(THEM),
            ME.chooses(DecisionKind::TriggerOrder, RING),
            Resolve,
            Resolve,
            ME.life(23),
            Resolve,
            ME.life(26),
        ]),
    Scenario::setup()
        .titled("Prism Ring hears neither an opponent's spell nor one of another color")
        .interaction(&[BOLT])
        .battlefield(P0, &[MOUNTAIN, FOREST, FOREST])
        .hand(P0, &[RING, BEARS])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BOLT])
        .library(P1, &[ISLAND])
        .actions(&[
            ME.casts(RING),
            Resolve,
            ME.chooses_color(Colors::RED),
            ME.casts(BEARS),
            Resolve,
            ME.life(20),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            Resolve,
            ME.life(17),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(ARBITER, REVEALED), (RING, CHOSEN_COLOR)];
