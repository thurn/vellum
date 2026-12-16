//! Library examples for tokens, party, and choice actions: incubate, landcycling,
//! Commander-only keywords in two-player play, party, populate, clash, and learn.

use vellum_card::{CounterKind, TurnStep, Zone};
use vellum_engine::DecisionKind;
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Pick, Resolve, THEM, advance_to};

use crate::{names, props};

const INCUBATOR_TOKEN: &str = "Incubator Token";
const PHYREXIAN_TOKEN: &str = "Phyrexian Token";
const SKELETON_TOKEN: &str = "Skeleton Token";
const CENTAUR_TOKEN: &str = "Centaur Token";

/// Incubate ([CR 701.53](https://yawgatog.com/resources/magic-rules/#R70153)) creates an
/// Incubator token with +1/+1 counters that transforms into a 0/0 Phyrexian artifact creature.
pub const INCUBATE_SCENARIOS: &[Scenario] = &[Scenario::new(
    "Incubate creates an Incubator token with counters and transforms into a Phyrexian",
)
.hand(P0, &[names::SUNFALL])
.battlefield(
    P0,
    &[
        names::PLAINS,
        names::PLAINS,
        names::PLAINS,
        names::PLAINS,
        names::PLAINS,
        names::PLAINS,
        names::PLAINS,
        props::VANILLA.card,
    ],
)
.battlefield(P1, &[props::FLIER.card])
.actions(&[
    ME.casts(names::SUNFALL),
    Resolve,
    ME.has(Zone::Exile, props::VANILLA.card, 1),
    THEM.has(Zone::Exile, props::FLIER.card, 1),
    ME.counters(INCUBATOR_TOKEN, CounterKind::PlusOne, 2),
    ME.activates(INCUBATOR_TOKEN, 0),
    Resolve,
    ME.counters(PHYREXIAN_TOKEN, CounterKind::PlusOne, 2),
    ME.token_pt(PHYREXIAN_TOKEN, 2, 2),
])];

/// Landcycling ([CR 702.29e](https://yawgatog.com/resources/magic-rules/#R70229e)) discards the
/// card for its cycling cost to search for a land with the named basic land type.
pub const LANDCYCLING_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Landcycling discards to search for a matching land")
            .hand(P0, &[names::GENEROUS_ENT])
            .battlefield(P0, &[names::ISLAND])
            .library(P0, &[names::ISLAND, names::FOREST, names::PLAINS])
            .library(P1, &[names::PLAINS])
            .actions(&[
                ME.activates(names::GENEROUS_ENT, 1),
                Resolve,
                ME.picks_up_to(names::FOREST),
                ME.has(Zone::Graveyard, names::GENEROUS_ENT, 1),
                ME.has(Zone::Hand, names::FOREST, 1),
                ME.has_cards(Zone::Library, 2),
            ]),
    ];

/// Commander-only keywords such as choose a background
/// ([CR 702.124](https://yawgatog.com/resources/magic-rules/#R702124)) are inert in two-player
/// play while the card's other abilities function normally.
pub const COMMANDER_INERT_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Commander-only keyword is inert in two-player play")
            .battlefield(P0, &[names::GUT_TRUE_SOUL_ZEALOT, props::ARTIFACT.card])
            .library(P0, &[names::PLAINS])
            .library(P1, &[names::PLAINS])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(names::GUT_TRUE_SOUL_ZEALOT),
                Resolve,
                ME.yes(),
                ME.has(Zone::Graveyard, props::ARTIFACT.card, 1),
                ME.token_pt(SKELETON_TOKEN, 4, 1),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(14),
            ]),
    ];

/// Party ([CR 700.8](https://yawgatog.com/resources/magic-rules/#R7008)) counts up to one each
/// of Cleric, Rogue, Warrior, and Wizard among creatures you control.
pub const PARTY_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Party counts each distinct party creature type you control")
            .interaction(&[names::KEEPERS_OF_THE_FAITH, names::TRITON_SHORETHIEF])
            .at(1, P0, TurnStep::PrecombatMain)
            .hand(P0, &[names::KABIRA_OUTRIDER])
            .battlefield(
                P0,
                &[
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::KEEPERS_OF_THE_FAITH,
                    names::TRITON_SHORETHIEF,
                ],
            )
            .library(P0, &[names::PLAINS])
            .library(P1, &[names::PLAINS])
            .actions(&[
                ME.casts(names::KABIRA_OUTRIDER),
                Resolve,
                ME.targets(names::KABIRA_OUTRIDER),
                Resolve,
                ME.pt(names::KABIRA_OUTRIDER, 6, 6),
            ]),
    ];

/// Populate ([CR 701.30](https://yawgatog.com/resources/magic-rules/#R70130)) creates a token
/// that is a copy of a creature token you control.
pub const POPULATE_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Populate creates a copy of a creature token you control")
            .battlefield(
                P0,
                &[
                    names::VITU_GHAZI_GUILDMAGE,
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                ],
            )
            .actions(&[
                ME.activates(names::VITU_GHAZI_GUILDMAGE, 0),
                Resolve,
                ME.controls(CENTAUR_TOKEN, 1),
                ME.token_pt(CENTAUR_TOKEN, 3, 3),
                ME.activates(names::VITU_GHAZI_GUILDMAGE, 1),
                Resolve,
                ME.controls(CENTAUR_TOKEN, 2),
            ]),
    ];

/// Clash ([CR 701.31](https://yawgatog.com/resources/magic-rules/#R70131)) reveals the top card
/// of each clashing player's library, lets each put it on top or bottom, and compares mana values.
pub const CLASH_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Clash compares top library cards and lets each player choose top or bottom")
            .battlefield(P0, &[names::ISLAND, names::ISLAND])
            .hand(P0, &[names::WHIRLPOOL_WHELM, names::PLAINS])
            .battlefield(P1, &[props::VANILLA.card])
            .library(P0, &[props::FLIER.card, names::ISLAND])
            .library(P1, &[names::ISLAND, names::ISLAND])
            .actions(&[
                ME.casts(names::WHIRLPOOL_WHELM),
                Resolve,
                ME.yes(),
                THEM.yes(),
                ME.yes(),
                THEM.controls(props::VANILLA.card, 0),
                THEM.has(Zone::Hand, props::VANILLA.card, 0),
                THEM.library_top(&[props::VANILLA.card, names::ISLAND]),
            ]),
    ];

/// Learn ([CR 701.48](https://yawgatog.com/resources/magic-rules/#R70148)) lets you reveal a
/// Lesson card from outside the game and put it into your hand, or rummage.
pub const LEARN_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Learn reveals a Lesson from the sideboard and puts it into hand")
            .interaction(&[names::EARTHBENDING_LESSON])
            .battlefield(P0, &[names::PLAINS, names::PLAINS, names::PLAINS])
            .hand(P0, &[names::SPARRING_REGIMEN])
            .sideboard(P0, &[names::EARTHBENDING_LESSON])
            .actions(&[
                ME.casts(names::SPARRING_REGIMEN),
                Resolve,
                Resolve,
                ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                ME.picks_up_to(names::EARTHBENDING_LESSON),
                ME.has(Zone::Hand, names::EARTHBENDING_LESSON, 1),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::SUNFALL, INCUBATE_SCENARIOS),
    (names::GENEROUS_ENT, LANDCYCLING_SCENARIOS),
    (names::GUT_TRUE_SOUL_ZEALOT, COMMANDER_INERT_SCENARIOS),
    (names::KABIRA_OUTRIDER, PARTY_SCENARIOS),
    (names::VITU_GHAZI_GUILDMAGE, POPULATE_SCENARIOS),
    (names::WHIRLPOOL_WHELM, CLASH_SCENARIOS),
    (names::SPARRING_REGIMEN, LEARN_SCENARIOS),
];
