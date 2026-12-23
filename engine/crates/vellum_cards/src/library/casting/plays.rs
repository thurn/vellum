//! Rules-library scenarios for permissions to play cards from outside the hand that lands use too:
//! a land with an Adventure from exile, every card of a graveyard or some spells of it, and the
//! top card of a library while a permanent attacked this turn.

use vellum_card::FaceIx;
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, wins};

use crate::{names, props};

const MIDGAR: &str = names::MIDGAR_CITY_OF_MAKO;
const LINDBLUM: &str = names::LINDBLUM_INDUSTRIAL_REGENCY;
const HADES: &str = names::EMET_SELCH_UNSUNDERED;
const NOCTIS: &str = names::NOCTIS_PRINCE_OF_LUCIS;
const WHALE: &str = names::THE_LUNAR_WHALE;

/// A {1}{U} creature with no abilities.
const CREATURE: &str = props::VANILLA.card;
/// A {W} artifact.
const ARTIFACT: &str = props::ARTIFACT.card;
/// An artifact creature.
const CONSTRUCT: &str = props::COLORLESS_CREATURE.card;

/// A land with an Adventure is exiled as its Adventure resolves and is played from exile as a
/// land ([CR 716.3d]): "For as long as that card remains exiled, that player may play it." It
/// uses the turn's land play, so a player who has played one waits for their next turn
/// ([CR 305.2]).
///
/// [CR 305.2]: https://yawgatog.com/resources/magic-rules/#R3052
/// [CR 716.3d]: https://yawgatog.com/resources/magic-rules/#R7163d
pub const LAND_WITH_AN_ADVENTURE: &[Scenario] = &[
    Scenario::new("Midgar is played from exile once Reactor Raid has resolved")
        .hand(P0, &[MIDGAR])
        .battlefield(P0, &[names::SWAMP, names::SWAMP, names::SWAMP, CREATURE])
        .library(P0, &[names::PLAINS, names::PLAINS, names::PLAINS])
        .actions(&[
            ME.casts_face(MIDGAR, FaceIx::BACK),
            Resolve,
            ME.yes(),
            ME.has(Zone::Graveyard, CREATURE, 1),
            ME.has(Zone::Hand, names::PLAINS, 2),
            ME.has(Zone::Exile, MIDGAR, 1),
            ME.plays(MIDGAR),
            ME.controls(MIDGAR, 1),
            ME.tapped(MIDGAR, 1),
            ME.has(Zone::Exile, MIDGAR, 0),
        ]),
    Scenario::new("Midgar waits in exile for the next turn's land play")
        .hand(P0, &[MIDGAR, names::PLAINS])
        .battlefield(P0, &[names::SWAMP, names::SWAMP, names::SWAMP])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .library(P1, &[names::ISLAND, names::ISLAND])
        .actions(&[
            ME.plays(names::PLAINS),
            ME.casts_face(MIDGAR, FaceIx::BACK),
            Resolve,
            ME.has(Zone::Exile, MIDGAR, 1),
            advance_to(3, TurnStep::PrecombatMain),
            // To pass, to play the Island drawn, or to play Midgar.
            ME.deciding(DecisionKind::Priority, 3),
            ME.plays(MIDGAR),
            ME.controls(MIDGAR, 1),
        ]),
];

/// The same after an Adventure that is an instant, cast on the other player's turn: the land is
/// played only on one's own ([CR 305.3]): "A player can’t play a land, for any reason, if it
/// isn't their turn."
///
/// [CR 305.3]: https://yawgatog.com/resources/magic-rules/#R3053
pub const LAND_AFTER_AN_INSTANT: &[Scenario] =
    &[
        Scenario::new(
            "Lindblum is played on its owner's turn after Mage Siege on another player's",
        )
        .hand(P0, &[LINDBLUM])
        .battlefield(P0, &[names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN])
        .library(P0, &[names::ISLAND])
        .library(P1, &[names::ISLAND])
        .actions(&[
            advance_to(2, TurnStep::Upkeep),
            THEM.passes(),
            ME.casts_face(LINDBLUM, FaceIx::BACK),
            ME.controls("Wizard Token", 1),
            ME.has(Zone::Exile, LINDBLUM, 1),
            advance_to(3, TurnStep::PrecombatMain),
            ME.plays(LINDBLUM),
            ME.controls(LINDBLUM, 1),
        ]),
    ];

/// "During your turn, you may play cards from your graveyard.": lands and spells, for their
/// usual costs and at their usual times ([CR 601.3]), and none on another player's turn.
///
/// [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
pub const PLAY_FROM_GRAVEYARD: &[Scenario] = &[
    Scenario::new("Hades lets its controller play a land and cast a creature from the graveyard")
        .permanents(
            P0,
            &[
                Permanent::new(HADES).transformed(),
                Permanent::new(names::ISLAND),
            ],
        )
        .graveyard(P0, &[names::SWAMP, CREATURE])
        .actions(&[
            ME.plays(names::SWAMP),
            ME.casts(CREATURE),
            ME.tapped(names::SWAMP, 1),
            Resolve,
            ME.controls(CREATURE, 1),
            ME.has_cards(Zone::Graveyard, 0),
        ]),
    Scenario::new("a spell cast with Hades is exiled rather than put into the graveyard again")
        .permanents(
            P0,
            &[
                Permanent::new(HADES).transformed(),
                Permanent::new(names::MOUNTAIN),
            ],
        )
        .graveyard(P0, &[names::LIGHTNING_BOLT])
        .interaction(&[names::LIGHTNING_BOLT])
        .actions(&[
            ME.casts(names::LIGHTNING_BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            ME.has(Zone::Exile, names::LIGHTNING_BOLT, 1),
        ]),
    Scenario::new("Hades permits nothing on another player's turn")
        .permanents(
            P0,
            &[
                Permanent::new(HADES).transformed().tapped(),
                Permanent::new(names::MOUNTAIN),
            ],
        )
        .hand(P0, &[names::SHOCK])
        .graveyard(P0, &[names::LIGHTNING_BOLT])
        .library(P1, &[names::ISLAND])
        .interaction(&[names::LIGHTNING_BOLT, names::SHOCK])
        .actions(&[
            advance_to(2, TurnStep::Upkeep),
            THEM.passes(),
            // To pass, or to cast the instant in hand.
            ME.deciding(DecisionKind::Priority, 2),
        ]),
];

/// "You may cast artifact spells from your graveyard by paying 3 life in addition to paying
/// their other costs. If you cast a spell this way, that artifact enters with a finality counter
/// on it." The life is an additional cost ([CR 118.8]), which a player with less can't pay
/// ([CR 119.4]).
///
/// [CR 118.8]: https://yawgatog.com/resources/magic-rules/#R1188
/// [CR 119.4]: https://yawgatog.com/resources/magic-rules/#R1194
pub const ARTIFACTS_FOR_LIFE: &[Scenario] = &[
    Scenario::new("Noctis casts an artifact from the graveyard for its cost and 3 life")
        .life(P0, 4)
        .battlefield(P0, &[NOCTIS, names::PLAINS])
        .graveyard(P0, &[ARTIFACT, CREATURE])
        .actions(&[
            ME.casts(ARTIFACT),
            ME.life(1),
            ME.tapped(names::PLAINS, 1),
            Resolve,
            ME.controls(ARTIFACT, 1),
            ME.counters(ARTIFACT, CounterKind::Finality, 1),
        ]),
    Scenario::new("Noctis casts nothing for a player with less than 3 life")
        .life(P0, 2)
        .battlefield(P0, &[NOCTIS, names::PLAINS])
        .hand(P0, &[names::PLAINS])
        .graveyard(P0, &[ARTIFACT])
        .actions(&[
            // To pass, or to play the land in hand.
            ME.deciding(DecisionKind::Priority, 2),
        ]),
    Scenario::new("a player may pay their last 3 life for Noctis and loses the game")
        .life(P0, 3)
        .battlefield(P0, &[NOCTIS, names::PLAINS])
        .graveyard(P0, &[ARTIFACT])
        .actions(&[ME.casts(ARTIFACT), wins(THEM)]),
    Scenario::new("an artifact creature cast with Noctis is exiled as it dies")
        .battlefield(P0, &[NOCTIS, CONSTRUCT, names::MOUNTAIN, names::MOUNTAIN])
        .hand(P0, &[names::PYROCLASM])
        .graveyard(P0, &[CONSTRUCT])
        .interaction(&[names::PYROCLASM])
        .actions(&[
            ME.casts(CONSTRUCT),
            ME.life(17),
            Resolve,
            ME.controls(CONSTRUCT, 2),
            ME.casts(names::PYROCLASM),
            Resolve,
            ME.has(Zone::Exile, CONSTRUCT, 1),
            ME.has(Zone::Graveyard, CONSTRUCT, 1),
        ]),
];

/// "As long as The Lunar Whale attacked this turn, you may play the top card of your library.":
/// a land and then a spell, and nothing before the Vehicle has attacked.
pub const TOP_CARD_AFTER_ATTACKING: &[Scenario] = &[
    Scenario::new("The Lunar Whale plays cards from the library once it has attacked")
        .battlefield(P0, &[WHALE, CREATURE, names::ISLAND])
        .library(P0, &[names::SWAMP, CREATURE, names::PLAINS])
        .actions(&[
            ME.activates(WHALE, 3),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(WHALE),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
            ME.plays(names::SWAMP),
            ME.casts(CREATURE),
            Resolve,
            ME.controls(names::SWAMP, 1),
            ME.controls(CREATURE, 2),
            ME.library_top(&[names::PLAINS]),
        ]),
    Scenario::new("The Lunar Whale plays nothing from the library before it attacks")
        .battlefield(P0, &[WHALE, names::ISLAND])
        .hand(P0, &[names::PLAINS])
        .library(P0, &[names::SWAMP])
        .actions(&[
            // To pass, or to play the land in hand.
            ME.deciding(DecisionKind::Priority, 2),
        ]),
];

/// This module's scenarios by the card that has the effect
/// ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (MIDGAR, LAND_WITH_AN_ADVENTURE),
    (LINDBLUM, LAND_AFTER_AN_INSTANT),
    (HADES, PLAY_FROM_GRAVEYARD),
    (NOCTIS, ARTIFACTS_FOR_LIFE),
    (WHALE, TOP_CARD_AFTER_ATTACKING),
];
