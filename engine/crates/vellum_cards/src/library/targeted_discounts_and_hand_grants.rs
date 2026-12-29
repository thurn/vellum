//! What a spell costs for what it targets, for what its caster controls and for the way its caster
//! pays an additional cost ([CR 601.2f]), and cascade that a permanent gives only the spells cast
//! from a hand ([CR 601.2i], [CR 702.85a]).
//!
//! [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
//! [CR 601.2i]: https://yawgatog.com/resources/magic-rules/#R6012i
//! [CR 702.85a]: https://yawgatog.com/resources/magic-rules/#R70285a

use vellum_card::{Castings, FaceIx};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, stack};

use crate::{names, props};

const BRUSH: &str = names::BRUSH_OFF;
const WITHERBLOOM: &str = names::WITHERBLOOM_THE_BALANCER;
const STONEGLIDER: &str = names::SOARING_STONEGLIDER;
const QUANDRIX: &str = names::QUANDRIX_THE_PROOF;
/// {2}{U}: "Draw two cards."
const DIVINATION: &str = names::DIVINATION;
/// {1}{R}: 3 damage to any target.
const HAMMER: &str = names::VOLCANIC_HAMMER;
/// {R}: 3 damage to target player or planeswalker.
const SPIKE: &str = names::LAVA_SPIKE;
/// {4}{R}: 5 damage to target player or planeswalker.
const AXE: &str = names::LAVA_AXE;
/// {R}, with flashback {2}{R}.
const LOOTING: &str = names::FAITHLESS_LOOTING;
/// {1}{R}: "Exile the top two cards of your library. Until the end of your next turn, you may play
/// those cards."
const IMPULSE: &str = names::RECKLESS_IMPULSE;
/// {1}{R}{G}, an instant with cascade.
const OUTBURST: &str = names::VIOLENT_OUTBURST;
/// "Spells cost {1} more to cast."
const SPHERE: &str = names::SPHERE_OF_RESISTANCE;
/// "The 'legend rule' doesn't apply."
const GALLERY: &str = names::MIRROR_GALLERY;
/// Lets its controller cast creature spells from their graveyard by foraging.
const ADEPT: &str = names::OSTEOMANCER_ADEPT;
/// {1}{G}.
const CREATURE: &str = props::GREEN_CREATURE.card;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;

/// Whether player 0 can cast `card` from `zone`.
const fn can_cast(zone: Zone, card: &'static str, available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: P0,
        zone,
        card,
        available,
    })
}

/// "This spell costs {1}{U} less to cast if it targets an instant or sorcery spell."
const BRUSHES: &[Scenario] = &[
    // Another instant in hand and the mana for it keep Brush Off on the stack until it is resolved.
    Scenario::new("Brush Off costs {1}{U} to counter a sorcery spell")
        .interaction(&[DIVINATION])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[ISLAND; 4])
        .hand(P0, &[BRUSH, props::INSTANT.card])
        .battlefield(P1, &[ISLAND; 3])
        .hand(P1, &[DIVINATION])
        .actions(&[
            THEM.casts(DIVINATION),
            ME.casts(BRUSH),
            ME.tapped(ISLAND, 2),
            Resolve,
            THEM.has(Zone::Graveyard, DIVINATION, 1),
        ]),
    Scenario::new("Brush Off costs its full price to counter a creature spell")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[ISLAND; 6])
        .hand(P0, &[BRUSH, props::INSTANT.card])
        .battlefield(P1, &[FOREST, FOREST])
        .hand(P1, &[CREATURE])
        .actions(&[
            THEM.casts(CREATURE),
            ME.casts(BRUSH),
            ME.tapped(ISLAND, 4),
            Resolve,
            THEM.has(Zone::Graveyard, CREATURE, 1),
        ]),
    // Three lands pay for neither {2}{U}{U} nor a cost with no target that lowers it.
    Scenario::new("Brush Off can't be cast at a creature spell for the lower price")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[ISLAND; 3])
        .hand(P0, &[BRUSH, props::INSTANT.card])
        .battlefield(P1, &[FOREST, FOREST])
        .hand(P1, &[CREATURE])
        .actions(&[
            THEM.casts(CREATURE),
            can_cast(Zone::Hand, props::INSTANT.card, true),
            can_cast(Zone::Hand, BRUSH, false),
        ]),
    // {2}{U}{U} and the tax of {1} make {3}{U}{U}, and {1}{U} less is {2}{U}.
    Scenario::new("A tax is added to Brush Off before its reduction")
        .interaction(&[DIVINATION, SPHERE])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, SPHERE],
        )
        .hand(P0, &[BRUSH, props::INSTANT.card])
        .battlefield(P1, &[ISLAND; 4])
        .hand(P1, &[DIVINATION])
        .actions(&[
            THEM.casts(DIVINATION),
            ME.casts(BRUSH),
            ME.tapped(ISLAND, 3),
            Resolve,
            THEM.has(Zone::Graveyard, DIVINATION, 1),
        ]),
];

/// "Affinity for creatures" and "Instant and sorcery spells you cast have affinity for creatures."
const AFFINITIES: &[Scenario] = &[
    Scenario::new("Witherbloom's own affinity counts only its caster's creatures")
        .battlefield(
            P0,
            &[
                CREATURE, CREATURE, SWAMP, FOREST, SWAMP, SWAMP, SWAMP, SWAMP,
            ],
        )
        .battlefield(P1, &[CREATURE])
        .hand(P0, &[WITHERBLOOM])
        .actions(&[
            ME.casts(WITHERBLOOM),
            ME.tapped(SWAMP, 5),
            ME.tapped(FOREST, 1),
            Resolve,
            ME.controls(WITHERBLOOM, 1),
        ]),
    // Witherbloom and one other creature take {2} off {4}{R}. The opponent's creature doesn't count.
    Scenario::new("Witherbloom gives a sorcery spell affinity for creatures")
        .interaction(&[AXE])
        .battlefield(
            P0,
            &[
                WITHERBLOOM,
                CREATURE,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
            ],
        )
        .battlefield(P1, &[CREATURE])
        .hand(P0, &[AXE])
        .actions(&[
            ME.casts(AXE),
            ME.targets_player(THEM),
            ME.tapped(MOUNTAIN, 3),
            Resolve,
            THEM.life(15),
        ]),
    Scenario::new("Witherbloom gives a creature spell no affinity")
        .battlefield(P0, &[WITHERBLOOM, FOREST, FOREST])
        .hand(P0, &[CREATURE])
        .actions(&[ME.casts(CREATURE), ME.tapped(FOREST, 2)]),
    // Four creatures take away all of {2} and none of {U}.
    Scenario::new("Affinity from Witherbloom leaves the colored mana to pay")
        .interaction(&[DIVINATION])
        .battlefield(
            P0,
            &[WITHERBLOOM, CREATURE, CREATURE, CREATURE, ISLAND, ISLAND],
        )
        .hand(P0, &[DIVINATION])
        .library(P0, &[ISLAND; 3])
        .actions(&[ME.casts(DIVINATION), ME.tapped(ISLAND, 1)]),
    // Each of the two gives an instance that counts both creatures (see CR 702.41b): "If a spell has multiple instances of
    // affinity, each of them applies."
    Scenario::new("Two Witherblooms give a sorcery spell two instances of affinity")
        .interaction(&[AXE, GALLERY])
        .battlefield(P0, &[WITHERBLOOM, WITHERBLOOM, GALLERY, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[AXE])
        .actions(&[
            ME.casts(AXE),
            ME.targets_player(THEM),
            ME.tapped(MOUNTAIN, 1),
            Resolve,
            THEM.life(15),
        ]),
    Scenario::new("Witherbloom gives a sorcery spell cast from exile affinity")
        .interaction(&[IMPULSE, AXE])
        .battlefield(
            P0,
            &[
                WITHERBLOOM,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
            ],
        )
        .hand(P0, &[IMPULSE])
        .library(P0, &[AXE, PLAINS, PLAINS])
        .actions(&[
            ME.casts(IMPULSE),
            ME.tapped(MOUNTAIN, 1),
            Resolve,
            ME.has(Zone::Exile, AXE, 1),
            ME.casts(AXE),
            ME.targets_player(THEM),
            ME.tapped(MOUNTAIN, 5),
        ]),
    Scenario::new("Witherbloom gives an opponent's sorcery spell no affinity")
        .interaction(&[DIVINATION])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[WITHERBLOOM])
        .battlefield(P1, &[CREATURE, ISLAND, ISLAND, ISLAND])
        .hand(P1, &[DIVINATION])
        .library(P1, &[ISLAND; 3])
        .actions(&[THEM.casts(DIVINATION), THEM.tapped(ISLAND, 3)]),
];

/// The answer to how to pay Soaring Stoneglider's additional cost, by the number of the
/// alternative: 0 exiles two cards and 1 pays {1}{W}.
const fn pays(way: u64) -> Action {
    ME.answers(DecisionKind::Mode, Pick::Number { n: way })
}

/// Player 0 casts the Stoneglider in their graveyard by foraging, which exiles three cards.
const FORAGED: Action = Action::Cast {
    player: P0,
    card: STONEGLIDER,
    face: FaceIx::FRONT,
    costs: Castings::NONE.with_added_way(0),
};

/// "As an additional cost to cast this spell, exile two cards from your graveyard or pay {1}{W}."
const GLIDES: &[Scenario] = &[
    Scenario::new("Soaring Stoneglider's caster with an empty graveyard pays {1}{W}")
        .battlefield(P0, &[PLAINS; 5])
        .hand(P0, &[STONEGLIDER])
        .actions(&[
            ME.casts(STONEGLIDER),
            ME.tapped(PLAINS, 5),
            Resolve,
            ME.controls(STONEGLIDER, 1),
        ]),
    Scenario::new("One card in the graveyard pays no part of Soaring Stoneglider's cost")
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS])
        // Something the four lands do pay for, so that player 0 keeps priority.
        .hand(P0, &[STONEGLIDER, props::EQUIPMENT.card])
        .graveyard(P0, &[ISLAND])
        .actions(&[can_cast(Zone::Hand, STONEGLIDER, false)]),
    Scenario::new("Two cards in the graveyard pay Soaring Stoneglider's additional cost")
        .battlefield(P0, &[PLAINS; 3])
        .hand(P0, &[STONEGLIDER])
        .graveyard(P0, &[ISLAND, SWAMP])
        .actions(&[
            ME.casts(STONEGLIDER),
            ME.tapped(PLAINS, 3),
            ME.has_cards(Zone::Graveyard, 0),
            ME.has_cards(Zone::Exile, 2),
            Resolve,
            ME.controls(STONEGLIDER, 1),
        ]),
    Scenario::new("Exiling two cards for Soaring Stoneglider leaves the extra mana unpaid")
        .battlefield(P0, &[PLAINS; 5])
        .hand(P0, &[STONEGLIDER])
        .graveyard(P0, &[ISLAND, SWAMP])
        .actions(&[
            ME.casts(STONEGLIDER),
            pays(0),
            ME.tapped(PLAINS, 3),
            ME.has_cards(Zone::Exile, 2),
        ]),
    Scenario::new("Paying {1}{W} for Soaring Stoneglider exiles nothing")
        .battlefield(P0, &[PLAINS; 5])
        .hand(P0, &[STONEGLIDER])
        .graveyard(P0, &[ISLAND, SWAMP])
        .actions(&[
            ME.casts(STONEGLIDER),
            pays(1),
            ME.tapped(PLAINS, 5),
            ME.has_cards(Zone::Graveyard, 2),
            ME.has_cards(Zone::Exile, 0),
        ]),
    Scenario::new("A tax is paid beside the two cards exiled for Soaring Stoneglider")
        .interaction(&[SPHERE])
        .battlefield(P0, &[SPHERE, PLAINS, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[STONEGLIDER])
        .graveyard(P0, &[ISLAND, SWAMP])
        .actions(&[
            ME.casts(STONEGLIDER),
            ME.tapped(PLAINS, 4),
            ME.has_cards(Zone::Exile, 2),
        ]),
    Scenario::new("With a tax five lands are too few for Soaring Stoneglider's {1}{W}")
        .interaction(&[SPHERE])
        .battlefield(P0, &[SPHERE, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[STONEGLIDER, props::EQUIPMENT.card])
        .actions(&[can_cast(Zone::Hand, STONEGLIDER, false)]),
    // Foraging takes three cards and the additional cost two others.
    Scenario::new("Foraging and Soaring Stoneglider's own cost exile five different cards")
        .interaction(&[ADEPT])
        .battlefield(P0, &[ADEPT, PLAINS, PLAINS, PLAINS])
        .graveyard(P0, &[STONEGLIDER, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.activates(ADEPT, 0),
            Resolve,
            FORAGED,
            ME.has_cards(Zone::Exile, 5),
            ME.has_cards(Zone::Graveyard, 0),
            Resolve,
            ME.controls(STONEGLIDER, 1),
        ]),
    // Foraging leaves one card of the four, and the three lands pay only for {2}{W}.
    Scenario::new("Four other cards can't pay for foraging and Soaring Stoneglider's own cost")
        .interaction(&[ADEPT])
        .battlefield(P0, &[ADEPT, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[props::EQUIPMENT.card])
        .graveyard(P0, &[STONEGLIDER, ISLAND, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.activates(ADEPT, 0),
            Resolve,
            can_cast(Zone::Graveyard, STONEGLIDER, false),
        ]),
    // The two cards are not offered, so {1}{W} is paid without a question.
    Scenario::new(
        "Foraging with four other cards leaves only {1}{W} to pay for Soaring Stoneglider",
    )
    .interaction(&[ADEPT])
    .battlefield(P0, &[ADEPT, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
    .graveyard(P0, &[STONEGLIDER, ISLAND, ISLAND, ISLAND, ISLAND])
    .actions(&[
        ME.activates(ADEPT, 0),
        Resolve,
        FORAGED,
        ME.tapped(PLAINS, 5),
        ME.has_cards(Zone::Exile, 3),
        ME.has_cards(Zone::Graveyard, 1),
    ]),
];

/// "Instant and sorcery spells you cast from your hand have cascade."
const CASCADES: &[Scenario] = &[
    // Cascade casts the Spike from exile, so it has no cascade of its own.
    Scenario::new("Quandrix gives cascade to a sorcery cast from hand and to none cast from exile")
        .interaction(&[HAMMER, SPIKE])
        .battlefield(P0, &[QUANDRIX, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[HAMMER])
        .library(P0, &[PLAINS, SPIKE, ISLAND])
        .actions(&[
            ME.casts(HAMMER),
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, SPIKE),
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            THEM.life(17),
            Resolve,
            THEM.life(14),
        ]),
    // The instant player 0 could respond with keeps the spells on the stack to be counted.
    Scenario::new("Quandrix gives a creature spell cast from hand no cascade")
        .battlefield(P0, &[QUANDRIX, FOREST, FOREST, ISLAND, ISLAND])
        .hand(P0, &[CREATURE, props::INSTANT.card])
        .library(P0, &[PLAINS, ISLAND])
        .actions(&[ME.casts(CREATURE), stack(1)]),
    Scenario::new("Quandrix gives a sorcery cast from a graveyard no cascade")
        .interaction(&[LOOTING])
        .battlefield(
            P0,
            &[QUANDRIX, MOUNTAIN, MOUNTAIN, MOUNTAIN, ISLAND, ISLAND],
        )
        .hand(P0, &[props::INSTANT.card])
        .graveyard(P0, &[LOOTING])
        .library(P0, &[PLAINS, ISLAND, SWAMP])
        .actions(&[
            Action::Cast {
                player: P0,
                card: LOOTING,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            stack(1),
        ]),
    Scenario::new("Quandrix gives an opponent's sorcery spell no cascade")
        .interaction(&[HAMMER])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[QUANDRIX, ISLAND, ISLAND])
        .hand(P0, &[props::INSTANT.card])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN])
        .hand(P1, &[HAMMER])
        .library(P1, &[PLAINS, ISLAND])
        .actions(&[THEM.casts(HAMMER), THEM.targets_player(ME), stack(1)]),
    // Each instance triggers by itself (see CR 702.85c): "If a spell has multiple instances of
    // cascade, each triggers separately."
    Scenario::new("An instant with cascade cast from hand has a second from Quandrix")
        .interaction(&[OUTBURST])
        .battlefield(P0, &[QUANDRIX, MOUNTAIN, MOUNTAIN, FOREST, ISLAND, ISLAND])
        .hand(P0, &[OUTBURST, props::INSTANT.card])
        .library(P0, &[PLAINS, ISLAND, SWAMP])
        .actions(&[
            ME.casts(OUTBURST),
            ME.chooses(DecisionKind::TriggerOrder, OUTBURST),
            stack(3),
        ]),
];

/// This module's scenarios by the card they show, which the oracles play as that card's
/// ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (BRUSH, BRUSHES),
    (WITHERBLOOM, AFFINITIES),
    (STONEGLIDER, GLIDES),
    (QUANDRIX, CASCADES),
];
