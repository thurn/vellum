//! Ripple ([CR 702.60a]): "When you cast this spell, you may reveal the top N cards of your
//! library, or, if there are fewer than N cards in your library, you may reveal all the cards in
//! your library. If you reveal cards from your library this way, you may cast any of those cards
//! with the same name as this spell without paying their mana costs, then put all revealed cards
//! not cast this way on the bottom of your library in any order."
//!
//! [CR 702.60a]: https://yawgatog.com/resources/magic-rules/#R70260a

use vellum_card::FaceIx;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

/// {1}{R}: 2 damage to any target.
const FLAME: &str = names::SURGING_FLAME;
/// {2}{G}: an Aura that gives +2/+2.
const MIGHT: &str = names::SURGING_MIGHT;
/// {3}{U}: returns a permanent to its owner's hand.
const AETHER: &str = names::SURGING_AETHER;
/// {1}{B}: the target player discards a card.
const DEMENTIA: &str = names::SURGING_DEMENTIA;
/// {2}{W}: a 2/1 with first strike.
const SENTINELS: &str = names::SURGING_SENTINELS;
/// "Spells you cast have ripple 4."
const STONE: &str = names::THRUMMING_STONE;
const SPLIT: &str = names::FIRE_ICE;
const GIANT: &str = names::BONECRUSHER_GIANT;
const COUNTER: &str = names::COUNTERSPELL;
const TWINCAST: &str = names::TWINCAST;
const UNSUMMON: &str = names::UNSUMMON;
const BOLT: &str = names::LIGHTNING_BOLT;
const BEAR: &str = props::VANILLA.card;
const FLIER: &str = props::FLIER.card;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;

/// Declines to cast another of the cards offered.
const NO_MORE: Action = ME.answers(DecisionKind::CastOffer, Pick::Pass);
/// Casts the Surging Flame offered.
const CASTS_FLAME: Action = ME.chooses(DecisionKind::CastOffer, FLAME);

/// Two Mountains and a Surging Flame to cast with them.
const fn flame(name: &'static str) -> Scenario {
    Scenario::new(name)
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .hand(P0, &[FLAME])
}

pub const FLAMES: &[Scenario] = &[
    // The spell cast this way is cast, so its own ripple triggers and reveals four cards more.
    flame("Surging Flame ripples into another, whose own ripple finds a third")
        .library(
            P0,
            &[
                FLAME, FOREST, FOREST, FOREST, FLAME, FOREST, FOREST, FOREST, FOREST,
            ],
        )
        .actions(&[
            ME.casts(FLAME),
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            ME.yes(),
            CASTS_FLAME,
            ME.targets_player(THEM),
            stack(3),
            ME.library_top(&[FLAME, FOREST]),
            Resolve,
            ME.yes(),
            CASTS_FLAME,
            ME.targets_player(THEM),
            stack(4),
            ME.has_cards(Zone::Library, 7),
            Resolve,
            ME.no(),
            Resolve,
            Resolve,
            Resolve,
            THEM.life(14),
            ME.has(Zone::Graveyard, FLAME, 3),
        ]),
    flame("Surging Flame casts two cards of one reveal")
        .library(P0, &[FLAME, FOREST, FLAME, FOREST])
        .actions(&[
            ME.casts(FLAME),
            ME.targets_player(THEM),
            Resolve,
            ME.yes(),
            CASTS_FLAME,
            ME.targets_player(THEM),
            CASTS_FLAME,
            ME.targets_player(THEM),
            ME.has_cards(Zone::Library, 2),
        ]),
    flame("A player who declines ripple keeps the order of their library")
        .library(P0, &[FLAME, FOREST, ISLAND, SWAMP, PLAINS])
        .actions(&[
            ME.casts(FLAME),
            ME.targets_player(THEM),
            Resolve,
            ME.no(),
            ME.library_top(&[FLAME, FOREST, ISLAND, SWAMP, PLAINS]),
        ]),
    flame("A revealed Surging Flame that is not cast goes to the bottom")
        .library(P0, &[FOREST, FLAME, FOREST, FOREST, PLAINS])
        .actions(&[
            ME.casts(FLAME),
            ME.targets_player(THEM),
            Resolve,
            ME.yes(),
            NO_MORE,
            ME.picks(FLAME),
            ME.library_top(&[PLAINS, FLAME, FOREST, FOREST, FOREST]),
        ]),
    // With no card of the name there is no offer, and the player still orders what they revealed.
    flame("Ripple that finds nothing puts the cards on the bottom in the order chosen")
        .library(P0, &[FOREST, ISLAND, SWAMP, PLAINS, MOUNTAIN])
        .actions(&[
            ME.casts(FLAME),
            ME.targets_player(THEM),
            Resolve,
            ME.yes(),
            ME.picks(PLAINS),
            ME.picks(FOREST),
            ME.picks(SWAMP),
            ME.library_top(&[MOUNTAIN, PLAINS, FOREST, SWAMP, ISLAND]),
        ]),
    // The name is the one the spell had on the stack (see CR 608.2h).
    flame("Ripple still finds the spell's name after the spell is countered")
        .library(P0, &[FLAME, FOREST, FOREST, FOREST])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[COUNTER])
        .actions(&[
            ME.casts(FLAME),
            ME.targets_player(THEM),
            THEM.casts(COUNTER),
            Resolve,
            ME.has(Zone::Graveyard, FLAME, 1),
            stack(1),
            Resolve,
            ME.yes(),
            CASTS_FLAME,
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            ME.no(),
            Resolve,
            THEM.life(18),
        ]),
    flame("Ripple 4 reveals all of a library of three cards")
        .library(P0, &[FOREST, FOREST, FLAME])
        .actions(&[
            ME.casts(FLAME),
            ME.targets_player(THEM),
            Resolve,
            ME.yes(),
            CASTS_FLAME,
            ME.targets_player(THEM),
            stack(3),
            ME.has_cards(Zone::Library, 2),
            Resolve,
            ME.no(),
            Resolve,
            Resolve,
            THEM.life(16),
        ]),
    flame("Ripple asks nothing of a player with no library")
        .library(P0, &[])
        .actions(&[
            ME.casts(FLAME),
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            stack(1),
            Resolve,
            THEM.life(18),
        ]),
    // A copy is put on the stack and not cast (see CR 707.10).
    flame("A copy of Surging Flame does not ripple")
        .interaction(&[TWINCAST])
        .library(P0, &[FOREST, FOREST])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[TWINCAST])
        .library(P1, &[FLAME, FLAME])
        .actions(&[
            ME.casts(FLAME),
            ME.targets_player(THEM),
            THEM.casts(TWINCAST),
            THEM.targets_player(ME),
            stack(3),
            Resolve,
            ME.life(18),
            stack(2),
            Resolve,
            ME.no(),
            THEM.life(18),
        ]),
];

pub const MIGHTS: &[Scenario] = &[
    Scenario::new("Surging Might ripples into another on the same creature")
        .battlefield(P0, &[FOREST, FOREST, FOREST, BEAR])
        .hand(P0, &[MIGHT])
        .library(P0, &[FOREST, FOREST, MIGHT, FOREST])
        .battlefield(P1, &[FLIER])
        .actions(&[
            ME.casts(MIGHT),
            ME.targets(BEAR),
            Resolve,
            ME.yes(),
            ME.chooses(DecisionKind::CastOffer, MIGHT),
            ME.targets(BEAR),
            stack(3),
            Resolve,
            ME.no(),
            Resolve,
            Resolve,
            ME.controls(MIGHT, 2),
            ME.pt(BEAR, 6, 5),
        ]),
    // An Aura spell needs a target, so with no creature left it can't be cast (see CR 303.4a).
    Scenario::new("Surging Might is not offered when nothing can be enchanted")
        .interaction(&[UNSUMMON])
        .battlefield(P0, &[FOREST, FOREST, FOREST, BEAR])
        .hand(P0, &[MIGHT])
        .library(P0, &[MIGHT, MIGHT, MIGHT, MIGHT])
        .battlefield(P1, &[ISLAND])
        .hand(P1, &[UNSUMMON])
        .actions(&[
            ME.casts(MIGHT),
            THEM.casts(UNSUMMON),
            Resolve,
            ME.has(Zone::Hand, BEAR, 1),
            Resolve,
            ME.yes(),
            ME.has_cards(Zone::Library, 4),
        ]),
];

pub const AETHERS: &[Scenario] =
    &[
        Scenario::new("Surging Aether ripples and returns two permanents")
            .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
            .hand(P0, &[AETHER])
            .library(P0, &[AETHER, FOREST, FOREST, FOREST])
            .battlefield(P1, &[BEAR, PLAINS])
            .actions(&[
                ME.casts(AETHER),
                ME.targets(BEAR),
                Resolve,
                ME.yes(),
                ME.chooses(DecisionKind::CastOffer, AETHER),
                ME.targets(PLAINS),
                Resolve,
                ME.no(),
                Resolve,
                THEM.has(Zone::Hand, PLAINS, 1),
                Resolve,
                THEM.has(Zone::Hand, BEAR, 1),
            ]),
    ];

pub const DEMENTIAS: &[Scenario] =
    &[
        Scenario::new("Surging Dementia ripples and its target discards twice")
            .battlefield(P0, &[SWAMP, SWAMP])
            .hand(P0, &[DEMENTIA])
            .library(P0, &[DEMENTIA, FOREST, FOREST, FOREST])
            .hand(P1, &[PLAINS, PLAINS, PLAINS])
            .actions(&[
                ME.casts(DEMENTIA),
                ME.targets_player(THEM),
                Resolve,
                ME.yes(),
                ME.chooses(DecisionKind::CastOffer, DEMENTIA),
                ME.targets_player(THEM),
                Resolve,
                ME.no(),
                Resolve,
                THEM.has_cards(Zone::Hand, 2),
                Resolve,
                THEM.has_cards(Zone::Hand, 1),
            ]),
    ];

pub const TROOPS: &[Scenario] = &[
    Scenario::new("Surging Sentinels ripples into another creature")
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS])
        .hand(P0, &[SENTINELS])
        .library(P0, &[FOREST, SENTINELS, FOREST, FOREST])
        .actions(&[
            ME.casts(SENTINELS),
            Resolve,
            ME.yes(),
            ME.chooses(DecisionKind::CastOffer, SENTINELS),
            Resolve,
            ME.no(),
            Resolve,
            ME.controls(SENTINELS, 1),
            Resolve,
            ME.controls(SENTINELS, 2),
        ]),
];

pub const STONES: &[Scenario] = &[
    Scenario::new("Thrumming Stone gives ripple to a spell without it")
        .interaction(&[BOLT])
        .battlefield(P0, &[STONE, MOUNTAIN])
        .hand(P0, &[BOLT])
        .library(P0, &[BOLT, FOREST, FOREST, FOREST])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            ME.yes(),
            ME.chooses(DecisionKind::CastOffer, BOLT),
            ME.targets_player(THEM),
            stack(3),
            Resolve,
            ME.no(),
            Resolve,
            Resolve,
            THEM.life(14),
        ]),
    // See CR 702.60b: "If a spell has multiple instances of ripple, each triggers separately."
    Scenario::new("Surging Flame under Thrumming Stone ripples twice")
        .interaction(&[FLAME])
        .battlefield(P0, &[STONE, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[FLAME])
        .library(P0, &[FOREST; 9])
        .actions(&[
            ME.casts(FLAME),
            ME.targets_player(THEM),
            ME.chooses(DecisionKind::TriggerOrder, FLAME),
            stack(3),
            Resolve,
            ME.yes(),
            stack(2),
            Resolve,
            ME.yes(),
            stack(1),
            Resolve,
            THEM.life(18),
        ]),
    Scenario::new("Thrumming Stone gives nothing to an opponent's spell")
        .interaction(&[BOLT])
        .battlefield(P0, &[STONE])
        .library(P0, &[FOREST, FOREST])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BOLT])
        .library(P1, &[BOLT, FOREST, FOREST])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            stack(1),
            Resolve,
            ME.life(17),
        ]),
    // Ice has one name on the stack. The card in the library has both (see CR 709.4a), and
    // either half of it may be cast.
    Scenario::new("Ice cast under Thrumming Stone finds another Fire // Ice")
        .interaction(&[SPLIT])
        .battlefield(P0, &[STONE, ISLAND, ISLAND])
        .hand(P0, &[SPLIT])
        .library(P0, &[SPLIT, FOREST, FOREST, FOREST, FOREST])
        .battlefield(P1, &[BEAR])
        .actions(&[
            ME.casts_face(SPLIT, FaceIx::BACK),
            ME.targets(BEAR),
            stack(2),
            Resolve,
            ME.yes(),
            ME.deciding(DecisionKind::CastOffer, 3),
            NO_MORE,
        ]),
    // Off the stack an adventurer card has only its normal name (see CR 715.4), so the Adventure
    // finds nothing and the creature finds the card.
    Scenario::new("Stomp cast under Thrumming Stone does not find Bonecrusher Giant")
        .interaction(&[GIANT])
        .battlefield(P0, &[STONE, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[GIANT])
        .library(P0, &[GIANT, GIANT, GIANT, GIANT])
        .actions(&[
            ME.casts_face(GIANT, FaceIx::BACK),
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            ME.yes(),
            THEM.life(18),
            ME.has_cards(Zone::Library, 4),
        ]),
    Scenario::new("Bonecrusher Giant cast under Thrumming Stone finds another")
        .interaction(&[GIANT])
        .battlefield(P0, &[STONE, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[GIANT])
        .library(P0, &[GIANT, FOREST, FOREST, FOREST])
        .actions(&[
            ME.casts(GIANT),
            stack(2),
            Resolve,
            ME.yes(),
            ME.chooses(DecisionKind::CastOffer, GIANT),
            stack(3),
            Resolve,
            ME.no(),
            Resolve,
            Resolve,
            ME.controls(GIANT, 2),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as that
/// card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (FLAME, FLAMES),
    (MIGHT, MIGHTS),
    (AETHER, AETHERS),
    (DEMENTIA, DEMENTIAS),
    (SENTINELS, TROOPS),
    (STONE, STONES),
];
