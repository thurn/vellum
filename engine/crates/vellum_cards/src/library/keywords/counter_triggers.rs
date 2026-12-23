//! Keyword abilities that count mana, damage or counters, or act when a creature dies.

use vellum_card::{CounterKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

const WAVE: &str = names::PARALLAX_WAVE;
const PRISM: &str = names::PENTAD_PRISM;
const RAVAGER: &str = names::ARCBOUND_RAVAGER;
const PRIMUS: &str = names::WOODFALL_PRIMUS;
const MYCOLOTH: &str = names::MYCOLOTH;
const SIDISI: &str = names::SIDISI_UNDEAD_VIZIER;
const BERSERKER: &str = names::STORMBLOOD_BERSERKER;
const WARBOSS: &str = names::LEGION_WARBOSS;
const FREEBLADE: &str = names::TOPAN_FREEBLADE;
const KUMO: &str = names::VENERABLE_KUMO;
const BEAR: &str = props::VANILLA.card;
const ARTIFACT: &str = props::ARTIFACT.card;

/// Fading ([CR 702.32a](https://yawgatog.com/resources/magic-rules/#R70232a)) sacrifices the
/// permanent when an upkeep cannot remove a fade counter.
pub const FADING_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Fading sacrifices Parallax Wave on the upkeep after its last counter")
            .hand(P0, &[WAVE])
            .battlefield(P0, &[names::PLAINS; 4])
            .library(P0, &[names::PLAINS; 6])
            .library(P1, &[names::ISLAND; 6])
            .actions(&[
                ME.casts(WAVE),
                Resolve,
                ME.counters(WAVE, CounterKind::Fade, 5),
                advance_to(11, TurnStep::Upkeep),
                Resolve,
                ME.counters(WAVE, CounterKind::Fade, 0),
                ME.controls(WAVE, 1),
                advance_to(13, TurnStep::Upkeep),
                Resolve,
                Resolve,
                ME.has(Zone::Graveyard, WAVE, 1),
            ]),
    ];

/// Sunburst ([CR 702.44a](https://yawgatog.com/resources/magic-rules/#R70244a)) gives a
/// noncreature spell a charge counter for each color of mana spent to cast it.
pub const SUNBURST_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Sunburst gives Pentad Prism one counter for blue and colorless mana")
            .hand(P0, &[PRISM])
            .battlefield(P0, &[names::ISLAND, names::WASTES])
            .actions(&[
                ME.casts(PRISM),
                Resolve,
                ME.counters(PRISM, CounterKind::Charge, 1),
            ]),
    ];

/// Modular ([CR 702.43a](https://yawgatog.com/resources/magic-rules/#R70243a)) adds counters
/// on entry. When the creature dies, its controller may put as many +1/+1 counters as it had
/// on a target artifact creature.
pub const MODULAR_SCENARIOS: &[Scenario] = &[
    Scenario::new("Modular gives Arcbound Ravager's entry counter to Myr Retriever on death")
        .interaction(&[names::DAMN, names::MYR_RETRIEVER])
        .hand(P0, &[RAVAGER, names::DAMN])
        .battlefield(
            P0,
            &[
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::MYR_RETRIEVER,
            ],
        )
        .actions(&[
            ME.casts(RAVAGER),
            Resolve,
            ME.counters(RAVAGER, CounterKind::PlusOne, 1),
            ME.casts(names::DAMN),
            ME.targets(RAVAGER),
            Resolve,
            ME.has(Zone::Graveyard, RAVAGER, 1),
            Resolve,
            ME.yes(),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.counters(names::MYR_RETRIEVER, CounterKind::PlusOne, 1),
        ]),
    // The Ravager dies in the same check in which its +1/+1 and -1/-1 counters would cancel,
    // and modular counts the counters it had before that check ([CR 704.8]): "If a
    // state-based action results in a permanent leaving the battlefield at the same time
    // other state-based actions were performed, that permanent's last known information is
    // derived from the game state before any of those state-based actions were performed."
    //
    // [CR 704.8]: https://yawgatog.com/resources/magic-rules/#R7048
    Scenario::new("Arcbound Ravager killed by -1/-1 counters moves its +1/+1 counters")
        .interaction(&[names::SKINRENDER, names::MYR_RETRIEVER])
        .battlefield(P0, &[names::SWAMP; 4])
        .permanents(
            P0,
            &[
                Permanent::new(RAVAGER).counters(CounterKind::PlusOne, 2),
                Permanent::new(names::MYR_RETRIEVER),
            ],
        )
        .hand(P0, &[names::SKINRENDER])
        .actions(&[
            ME.casts(names::SKINRENDER),
            Resolve,
            ME.targets(RAVAGER),
            Resolve,
            ME.has(Zone::Graveyard, RAVAGER, 1),
            Resolve,
            ME.yes(),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.counters(names::MYR_RETRIEVER, CounterKind::PlusOne, 2),
        ]),
];

/// Persist ([CR 702.79a](https://yawgatog.com/resources/magic-rules/#R70279a)) returns a
/// creature that died without a -1/-1 counter to the battlefield with one.
pub const PERSIST_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Persist returns Woodfall Primus from the graveyard with a -1/-1 counter")
            .interaction(&[names::DAMN])
            .hand(P0, &[names::DAMN])
            .battlefield(P0, &[names::SWAMP, names::SWAMP, PRIMUS])
            .battlefield(P1, &[ARTIFACT])
            .actions(&[
                ME.casts(names::DAMN),
                Resolve,
                ME.has(Zone::Graveyard, PRIMUS, 1),
                Resolve,
                ME.targets(ARTIFACT),
                Resolve,
                ME.counters(PRIMUS, CounterKind::MinusOne, 1),
                THEM.controls(ARTIFACT, 0),
            ]),
    ];

/// Persist reads the counters the creature had before the state-based check that put it into
/// the graveyard ([CR 704.8](https://yawgatog.com/resources/magic-rules/#R7048)), so Kitchen
/// Finks that dies with a -1/-1 counter stays there, though a +1/+1 counter would have
/// cancelled it in the same check.
pub const PERSIST_CANCEL_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Persist sees the -1/-1 counter of a Kitchen Finks that dies holding both")
            .interaction(&[names::KAPOW])
            .hand(P0, &[names::KAPOW])
            .battlefield(P0, &[names::FOREST; 3])
            .permanents(
                P0,
                &[Permanent::new(names::KITCHEN_FINKS).counters(CounterKind::MinusOne, 1)],
            )
            .battlefield(P1, &[BEAR])
            .actions(&[
                ME.casts(names::KAPOW),
                Resolve,
                ME.has(Zone::Graveyard, names::KITCHEN_FINKS, 1),
                ME.controls(names::KITCHEN_FINKS, 0),
            ]),
    ];

/// Devour ([CR 702.82a](https://yawgatog.com/resources/magic-rules/#R70282a)) gives Mycoloth
/// two +1/+1 counters for each creature sacrificed as it enters.
pub const DEVOUR_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Devour gives Mycoloth two counters for one sacrificed creature")
            .hand(P0, &[MYCOLOTH])
            .battlefield(
                P0,
                &[
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    BEAR,
                ],
            )
            .actions(&[
                ME.casts(MYCOLOTH),
                Resolve,
                ME.picks_up_to(BEAR),
                ME.has(Zone::Graveyard, BEAR, 1),
                ME.counters(MYCOLOTH, CounterKind::PlusOne, 2),
            ]),
    ];

/// Exploit ([CR 702.110](https://yawgatog.com/resources/magic-rules/#R702110)) lets Sidisi
/// sacrifice a creature on entry and triggers her search ability when she does.
pub const EXPLOIT_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Exploit lets Sidisi sacrifice a creature and search for a card")
            .hand(P0, &[SIDISI])
            .battlefield(
                P0,
                &[
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    BEAR,
                ],
            )
            .library(P0, &[names::ISLAND, names::PLAINS])
            .actions(&[
                ME.casts(SIDISI),
                Resolve,
                Resolve,
                ME.picks_up_to(BEAR),
                ME.has(Zone::Graveyard, BEAR, 1),
                Resolve,
                ME.yes(),
                ME.picks(names::ISLAND),
                ME.has(Zone::Hand, names::ISLAND, 1),
            ]),
    ];

/// Bloodthirst ([CR 702.54a](https://yawgatog.com/resources/magic-rules/#R70254a)) adds
/// counters as the creature enters if an opponent was dealt damage this turn.
pub const BLOODTHIRST_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Bloodthirst gives Stormblood Berserker two counters after noncombat damage")
            .interaction(&[names::LIGHTNING_BOLT])
            .hand(P0, &[BERSERKER, names::LIGHTNING_BOLT])
            .battlefield(P0, &[names::MOUNTAIN; 3])
            .actions(&[
                ME.casts(names::LIGHTNING_BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
                ME.casts(BERSERKER),
                Resolve,
                ME.counters(BERSERKER, CounterKind::PlusOne, 2),
            ]),
    ];

/// Mentor ([CR 702.134a](https://yawgatog.com/resources/magic-rules/#R702134a)) gives an
/// attacking creature with lesser power a +1/+1 counter when the mentor attacks.
pub const MENTOR_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Mentor grows Legion Warboss's attacking Goblin to 2/2")
            .battlefield(P0, &[WARBOSS])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                Resolve,
                ME.token_pt("Goblin Token", 1, 1),
                ME.passes(),
                ME.attacks_with(WARBOSS),
                Resolve,
                ME.attacking("Goblin Token", 1),
                ME.token_pt("Goblin Token", 2, 2),
            ]),
    ];

/// Renown ([CR 702.112a](https://yawgatog.com/resources/magic-rules/#R702112a)) adds a
/// counter and makes Topan Freeblade renowned the first time it hits a player in combat.
pub const RENOWN_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Renown gives Topan Freeblade one counter across two hits")
            .battlefield(P0, &[FREEBLADE])
            .library(P0, &[names::PLAINS; 2])
            .library(P1, &[names::ISLAND; 2])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(FREEBLADE),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(18),
                ME.counters(FREEBLADE, CounterKind::PlusOne, 1),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(FREEBLADE),
                advance_to(3, TurnStep::EndOfCombat),
                THEM.life(15),
                ME.counters(FREEBLADE, CounterKind::PlusOne, 1),
            ]),
    ];

/// Soulshift ([CR 702.46a](https://yawgatog.com/resources/magic-rules/#R70246a)) lets
/// Venerable Kumo return a Spirit with mana value four or less when it dies.
pub const SOULSHIFT_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Soulshift returns Kami of Old Stone when Venerable Kumo dies")
            .interaction(&[names::LIGHTNING_BOLT, names::KAMI_OF_OLD_STONE])
            .hand(P0, &[names::LIGHTNING_BOLT])
            .battlefield(P0, &[names::MOUNTAIN, KUMO])
            .graveyard(P0, &[names::KAMI_OF_OLD_STONE])
            .actions(&[
                ME.casts(names::LIGHTNING_BOLT),
                ME.targets(KUMO),
                Resolve,
                ME.has(Zone::Graveyard, KUMO, 1),
                Resolve,
                ME.yes(),
                ME.has(Zone::Hand, names::KAMI_OF_OLD_STONE, 1),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::PARALLAX_WAVE, FADING_SCENARIOS),
    (names::PENTAD_PRISM, SUNBURST_SCENARIOS),
    (names::ARCBOUND_RAVAGER, MODULAR_SCENARIOS),
    (names::WOODFALL_PRIMUS, PERSIST_SCENARIOS),
    (names::KITCHEN_FINKS, PERSIST_CANCEL_SCENARIOS),
    (names::MYCOLOTH, DEVOUR_SCENARIOS),
    (names::SIDISI_UNDEAD_VIZIER, EXPLOIT_SCENARIOS),
    (names::STORMBLOOD_BERSERKER, BLOODTHIRST_SCENARIOS),
    (names::LEGION_WARBOSS, MENTOR_SCENARIOS),
    (names::TOPAN_FREEBLADE, RENOWN_SCENARIOS),
    (names::VENERABLE_KUMO, SOULSHIFT_SCENARIOS),
];
