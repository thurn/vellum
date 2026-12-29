//! Counter removal prohibitions, shield-counter control durations, slumber-counter land types,
//! nonmana-ability land untap locks, and Class level changes.

use vellum_card::CounterKind;
use vellum_engine::TurnStep;
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::names::{
    ARIXMETHES_SLUMBERING_ISLE, FEAR_OF_SLEEP_PARALYSIS, FOREST, GHOSTLY_FLICKER, GOURMANDS_TALENT,
    GRIZZLY_BEARS, ISLAND, LIGHTNING_BOLT, MOUNTAIN, MUTAVAULT, OPT, SHIELD_BROKER, SOL_RING,
    TSABOS_WEB,
};

/// Stun counters can't be removed from permanents opponents control, while the stun replacement
/// still keeps the permanent tapped ([CR 122.1d](https://yawgatog.com/resources/magic-rules/#R1221d)).
pub const FEAR_OF_SLEEP_PARALYSIS_SCENARIOS: &[Scenario] = &[Scenario::new(
    "opponent's stunned creature stays tapped and keeps its stun counter in untap",
)
.permanents(P0, &[Permanent::new(FEAR_OF_SLEEP_PARALYSIS).tapped()])
.permanents(
    P1,
    &[Permanent::new(GRIZZLY_BEARS)
        .tapped()
        .counters(CounterKind::Stun, 1)],
)
.actions(&[
    advance_to(2, TurnStep::PrecombatMain),
    THEM.tapped(GRIZZLY_BEARS, 1),
    THEM.counters(GRIZZLY_BEARS, CounterKind::Stun, 1),
])];

/// Control granted for as long as the creature has a shield counter ends when its last shield
/// counter is removed ([CR 611.2b](https://yawgatog.com/resources/magic-rules/#R6112b)).
pub const SHIELD_BROKER_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("losing the last shield counter ends control immediately")
            .interaction(&[LIGHTNING_BOLT])
            .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, MOUNTAIN])
            .battlefield(P1, &[GRIZZLY_BEARS])
            .hand(P0, &[SHIELD_BROKER, LIGHTNING_BOLT])
            .actions(&[
                ME.casts(SHIELD_BROKER),
                Resolve,
                Resolve,
                ME.controls(GRIZZLY_BEARS, 1),
                ME.counters(GRIZZLY_BEARS, CounterKind::Shield, 1),
                ME.casts(LIGHTNING_BOLT),
                ME.targets(GRIZZLY_BEARS),
                Resolve,
                THEM.controls(GRIZZLY_BEARS, 1),
                THEM.counters(GRIZZLY_BEARS, CounterKind::Shield, 0),
            ]),
    ];

/// Slumber counters make Arixmethes a land on the battlefield; blinking resets its slumber counters
/// and removing the last one makes it a creature again.
pub const ARIXMETHES_SCENARIOS: &[Scenario] = &[
    Scenario::new("blinking resets slumber counters and keeps it a land")
        .interaction(&[GHOSTLY_FLICKER])
        .permanents(
            P0,
            &[
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
                Permanent::new(ARIXMETHES_SLUMBERING_ISLE)
                    .tapped()
                    .counters(CounterKind::Slumber, 1),
            ],
        )
        .hand(P0, &[GHOSTLY_FLICKER])
        .actions(&[
            ME.creature(ARIXMETHES_SLUMBERING_ISLE, false),
            ME.casts(GHOSTLY_FLICKER),
            ME.targets(ARIXMETHES_SLUMBERING_ISLE),
            ME.no(),
            Resolve,
            ME.tapped(ARIXMETHES_SLUMBERING_ISLE, 1),
            ME.counters(ARIXMETHES_SLUMBERING_ISLE, CounterKind::Slumber, 5),
            ME.creature(ARIXMETHES_SLUMBERING_ISLE, false),
        ]),
    Scenario::new("removing the last slumber counter turns it into a creature")
        .interaction(&[OPT])
        .permanents(
            P0,
            &[
                Permanent::new(ISLAND),
                Permanent::new(ARIXMETHES_SLUMBERING_ISLE)
                    .tapped()
                    .counters(CounterKind::Slumber, 1),
            ],
        )
        .hand(P0, &[OPT])
        .actions(&[
            ME.creature(ARIXMETHES_SLUMBERING_ISLE, false),
            ME.casts(OPT),
            Resolve,
            ME.yes(),
            ME.counters(ARIXMETHES_SLUMBERING_ISLE, CounterKind::Slumber, 0),
            ME.creature(ARIXMETHES_SLUMBERING_ISLE, true),
        ]),
];

/// A mana-only land untaps normally under Tsabo's Web, while a land with a nonmana activated
/// ability stays tapped.
pub const TSABOS_WEB_SCENARIOS: &[Scenario] = &[Scenario::new(
    "mana-only land untaps while land with nonmana activated ability stays tapped",
)
.interaction(&[MUTAVAULT])
.battlefield(P0, &[TSABOS_WEB])
.permanents(
    P1,
    &[
        Permanent::new(FOREST).tapped(),
        Permanent::new(MUTAVAULT).tapped(),
    ],
)
.actions(&[
    advance_to(2, TurnStep::PrecombatMain),
    THEM.tapped(FOREST, 0),
    THEM.tapped(MUTAVAULT, 1),
])];

/// Leveling Gourmand's Talent to level 2 grants the first-life-gain-each-turn trigger while
/// keeping the Food grant on your turn.
pub const GOURMANDS_TALENT_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("leveling up to level 2 triggers on first life gain from Food sacrifice")
            .interaction(&[SOL_RING])
            .battlefield(
                P0,
                &[
                    GOURMANDS_TALENT,
                    SOL_RING,
                    FOREST,
                    FOREST,
                    FOREST,
                    FOREST,
                    FOREST,
                ],
            )
            .actions(&[
                ME.activates(GOURMANDS_TALENT, 1),
                Resolve,
                ME.activates_granted(SOL_RING, 0),
                Resolve,
                Resolve,
                ME.life(23),
                ME.controls("Raccoon Token", 1),
            ]),
    ];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (FEAR_OF_SLEEP_PARALYSIS, FEAR_OF_SLEEP_PARALYSIS_SCENARIOS),
    (SHIELD_BROKER, SHIELD_BROKER_SCENARIOS),
    (ARIXMETHES_SLUMBERING_ISLE, ARIXMETHES_SCENARIOS),
    (TSABOS_WEB, TSABOS_WEB_SCENARIOS),
    (GOURMANDS_TALENT, GOURMANDS_TALENT_SCENARIOS),
];
