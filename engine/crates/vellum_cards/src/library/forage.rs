//! Forage ([CR 701.61a](https://yawgatog.com/resources/magic-rules/#R70161a)): "To forage
//! means “Exile three cards from your graveyard or sacrifice a Food.”"

use vellum_card::{Castings, FaceIx};
use vellum_engine::card::{Colors, ManaColor};
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const BODYGUARD: &str = names::BUSHY_BODYGUARD;
const SENTRIES: &str = names::TREETOP_SENTRIES;
const FORAGER: &str = names::CURIOUS_FORAGER;
const CULTIVATOR: &str = names::CORPSEBERRY_CULTIVATOR;
const THORNVAULT: &str = names::THORNVAULT_FORAGER;
const FEED: &str = names::FEED_THE_CYCLE;
const ADEPT: &str = names::OSTEOMANCER_ADEPT;
/// An artifact Food whose only trigger is as it enters.
const EGG: &str = names::GOLDEN_EGG;
/// Another, with no trigger as it leaves the battlefield.
const OTHER_FOOD: &str = names::CANDY_TRAIL;
const CREATURE: &str = props::GREEN_CREATURE.card;

/// The player forages by the way numbered `way`: 0 exiles three cards of their graveyard and
/// 1 sacrifices a Food.
const fn forage(way: u64) -> Action {
    ME.answers(DecisionKind::Mode, Pick::Number { n: way })
}

const BODYGUARDS: &[Scenario] = &[
    Scenario::new("Bushy Bodyguard forages by sacrificing a Food for two counters")
        .interaction(&[EGG])
        .hand(P0, &[BODYGUARD])
        .battlefield(P0, &[names::FOREST, names::FOREST, EGG])
        .actions(&[
            ME.casts(BODYGUARD),
            Resolve,
            Resolve,
            forage(1),
            ME.has(Zone::Graveyard, EGG, 1),
            ME.counters(BODYGUARD, CounterKind::PlusOne, 2),
        ]),
    Scenario::new("Foraging with one of two Foods keeps the other")
        .interaction(&[EGG, OTHER_FOOD])
        .hand(P0, &[BODYGUARD])
        .battlefield(P0, &[names::FOREST, names::FOREST, EGG, OTHER_FOOD])
        .actions(&[
            ME.casts(BODYGUARD),
            Resolve,
            Resolve,
            forage(1),
            ME.picks(OTHER_FOOD),
            ME.controls(EGG, 1),
            ME.has(Zone::Graveyard, OTHER_FOOD, 1),
            ME.counters(BODYGUARD, CounterKind::PlusOne, 2),
        ]),
];

const SENTRY: &[Scenario] =
    &[
        Scenario::new("Treetop Sentries exiles three cards to forage and draws")
            .hand(P0, &[SENTRIES])
            .battlefield(P0, &[names::FOREST; 4])
            .graveyard(P0, &[names::PLAINS; 3])
            .library(P0, &[names::ISLAND, names::ISLAND])
            .actions(&[
                ME.casts(SENTRIES),
                Resolve,
                Resolve,
                forage(0),
                ME.has_cards(Zone::Graveyard, 0),
                ME.has_cards(Zone::Exile, 3),
                ME.has_cards(Zone::Hand, 1),
            ]),
    ];

const CURIOUS: &[Scenario] =
    &[
        Scenario::new("Curious Forager returns a permanent card once it has foraged")
            .interaction(&[EGG])
            .hand(P0, &[FORAGER])
            .battlefield(P0, &[names::FOREST, names::FOREST, names::FOREST, EGG])
            .graveyard(P0, &[CREATURE])
            .actions(&[
                ME.casts(FORAGER),
                Resolve,
                Resolve,
                forage(1),
                ME.targets(CREATURE),
                Resolve,
                ME.has(Zone::Hand, CREATURE, 1),
                ME.has(Zone::Graveyard, EGG, 1),
            ]),
    ];

const CULTIVATORS: &[Scenario] =
    &[
        Scenario::new("Corpseberry Cultivator grows when its controller forages")
            .interaction(&[EGG])
            .battlefield(P0, &[CULTIVATOR, EGG])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                stack(1),
                Resolve,
                forage(1),
                stack(1),
                Resolve,
                ME.counters(CULTIVATOR, CounterKind::PlusOne, 1),
            ]),
    ];

const VAULT: &[Scenario] = &[
    Scenario::new("Thornvault Forager searches for a Squirrel card")
        .interaction(&[FORAGER])
        .battlefield(
            P0,
            &[
                THORNVAULT,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
            ],
        )
        .library(P0, &[names::ISLAND, FORAGER])
        .actions(&[
            ME.activates(THORNVAULT, 2),
            Resolve,
            ME.picks_up_to(FORAGER),
            ME.has(Zone::Hand, FORAGER, 1),
        ]),
    Scenario::new("Thornvault Forager exiles three cards for two mana of two colors")
        .hand(P0, &[props::COLORLESS_CREATURE.card])
        .battlefield(P0, &[THORNVAULT])
        .graveyard(P0, &[names::PLAINS; 3])
        .actions(&[
            ME.activates(THORNVAULT, 1),
            ME.chooses_color(Colors::RED),
            ME.chooses_color(Colors::BLUE),
            stack(0),
            ME.mana(ManaColor::Red, 1),
            ME.mana(ManaColor::Blue, 1),
            ME.tapped(THORNVAULT, 1),
            ME.has_cards(Zone::Exile, 3),
            ME.has_cards(Zone::Graveyard, 0),
        ]),
];

/// The creature in the graveyard cast by foraging the way numbered `way`.
const fn casts_by_foraging(way: u8) -> Action {
    Action::Cast {
        player: P0,
        card: CREATURE,
        face: FaceIx::FRONT,
        costs: Castings::NONE.with_graveyard_way(way),
    }
}

/// Foraging is an additional cost of a spell cast from the graveyard, and the creature enters
/// with a finality counter.
const ADEPTS: &[Scenario] = &[
    Scenario::new("Osteomancer Adept casts a creature by exiling three other cards")
        .battlefield(P0, &[ADEPT, names::FOREST, names::FOREST])
        .graveyard(P0, &[CREATURE, names::PLAINS, names::PLAINS, names::PLAINS])
        .actions(&[
            ME.activates(ADEPT, 0),
            Resolve,
            casts_by_foraging(0),
            ME.has_cards(Zone::Exile, 3),
            Resolve,
            ME.counters(CREATURE, CounterKind::Finality, 1),
        ]),
    Scenario::new("Osteomancer Adept casts a creature by sacrificing a Food")
        .interaction(&[EGG])
        .battlefield(P0, &[ADEPT, names::FOREST, names::FOREST, EGG])
        .graveyard(P0, &[CREATURE, names::PLAINS, names::PLAINS])
        .actions(&[
            ME.activates(ADEPT, 0),
            Resolve,
            casts_by_foraging(1),
            ME.has(Zone::Graveyard, EGG, 1),
            Resolve,
            ME.has_cards(Zone::Exile, 0),
            ME.counters(CREATURE, CounterKind::Finality, 1),
        ]),
];

/// With two Swamps the spell's {1}{B} is all the mana there is, so the Food pays.
const FEEDS: &[Scenario] =
    &[
        Scenario::new("Feed the Cycle sacrifices a Food in place of paying more")
            .interaction(&[EGG])
            .hand(P0, &[FEED])
            .battlefield(P0, &[names::SWAMP, names::SWAMP, EGG])
            .battlefield(P1, &[CREATURE])
            .actions(&[
                ME.casts(FEED),
                Resolve,
                THEM.controls(CREATURE, 0),
                ME.has(Zone::Graveyard, EGG, 1),
            ]),
    ];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (BODYGUARD, BODYGUARDS),
    (SENTRIES, SENTRY),
    (FORAGER, CURIOUS),
    (CULTIVATOR, CULTIVATORS),
    (THORNVAULT, VAULT),
    (FEED, FEEDS),
    (ADEPT, ADEPTS),
];
