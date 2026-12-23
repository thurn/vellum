//! Choices made while a spell or ability resolves
//! ([CR 608.2d](https://yawgatog.com/resources/magic-rules/#R6082d)).

use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{Counters, ME, Resolve, THEM};

use crate::{names, props};

const SPELLBINDER: &str = names::ELITE_SPELLBINDER;

/// A player who may choose a card may choose none, and then nothing is done to any
/// ([CR 608.2d](https://yawgatog.com/resources/magic-rules/#R6082d)): "If an effect of a
/// spell or ability offers any choices other than choices already made as part of casting
/// the spell, activating the ability, or otherwise putting the spell or ability on the
/// stack, the player announces these while applying the effect."
pub const SCENARIOS: &[Scenario] = &[Scenario::new("A player who may choose a card chooses none")
    .hand(P0, &[SPELLBINDER])
    .permanents(P0, &[Permanent::new(names::PLAINS); 3])
    .library(P0, &[names::PLAINS])
    .hand(P1, &[props::ARTIFACT.card, names::ISLAND])
    .library(P1, &[names::ISLAND])
    .actions(&[
        Action::cast(P0, SPELLBINDER),
        Action::Resolve,
        Action::Resolve,
        Action::answer(P0, DecisionKind::YesNo, Pick::No),
        Action::assert(Assertion::Count {
            player: P1,
            zone: Zone::Hand,
            card: Some(props::ARTIFACT.card),
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P1,
            zone: Zone::Exile,
            card: None,
            count: 0,
        }),
    ])];

/// A player may pay any amount of their energy as an effect resolves, from none to all of it
/// ([CR 107.1c](https://yawgatog.com/resources/magic-rules/#R1071c)): "If a rule or ability
/// instructs a player to choose “any number,” that player may choose any positive number or
/// zero." What follows reads the amount paid: Wrath of the Skies with X = 3 and 2 of the 3
/// energy paid destroys the mana value 0 and 2 permanents and keeps the mana value 3 one.
pub const PAY_ANY_COUNTERS: &[Scenario] = &[
    Scenario::new("Wrath of the Skies pays part of its energy and sweeps up to that mana value")
        .hand(P0, &[names::WRATH_OF_THE_SKIES])
        .permanents(P0, &[Permanent::new(names::PLAINS); 5])
        .battlefield(
            P1,
            &[names::ORNITHOPTER, names::GRIZZLY_BEARS, names::HIRED_BLADE],
        )
        .actions(&[
            ME.casts(names::WRATH_OF_THE_SKIES),
            ME.answers(DecisionKind::X, Pick::Number { n: 3 }),
            Resolve,
            ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
            ME.player_counters(CounterKind::Energy, 1),
            THEM.controls(names::ORNITHOPTER, 0),
            THEM.controls(names::GRIZZLY_BEARS, 0),
            THEM.controls(names::HIRED_BLADE, 1),
        ]),
    Scenario::new("Wrath of the Skies can pay 33 of 129 energy")
        .hand(P0, &[names::WRATH_OF_THE_SKIES])
        .permanents(P0, &[Permanent::new(names::PLAINS); 3])
        .player_counters(
            P0,
            &[Counters {
                kind: CounterKind::Energy,
                count: 128,
            }],
        )
        .battlefield(P1, &[names::GRIZZLY_BEARS])
        .actions(&[
            ME.casts(names::WRATH_OF_THE_SKIES),
            ME.answers(DecisionKind::X, Pick::Number { n: 1 }),
            Resolve,
            ME.answers(DecisionKind::Mode, Pick::Number { n: 33 }),
            ME.player_counters(CounterKind::Energy, 96),
            THEM.controls(names::GRIZZLY_BEARS, 0),
        ]),
];

/// A spell that says "Choose one or both —" may follow both of its modes
/// ([CR 700.2](https://yawgatog.com/resources/magic-rules/#R7002)): "A spell or ability is
/// modal if it has two or more options in a bulleted list preceded by instructions for a
/// player to choose a number of those options, such as “Choose one —.”" Overwhelming Surge
/// with both modes deals 3 damage to a 3/3 and destroys a noncreature artifact.
pub const MODE_RANGE: &[Scenario] =
    &[
        Scenario::new("Overwhelming Surge with both modes kills a 3/3 and destroys an artifact")
            .hand(P0, &[names::OVERWHELMING_SURGE])
            .permanents(P0, &[Permanent::new(names::MOUNTAIN); 3])
            .battlefield(
                P1,
                &[props::ARTIFACT.card, props::GREEN_WHITE_CREATURE.card],
            )
            .actions(&[
                ME.casts(names::OVERWHELMING_SURGE),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                Resolve,
                THEM.controls(props::GREEN_WHITE_CREATURE.card, 0),
                THEM.controls(props::ARTIFACT.card, 0),
            ]),
    ];

/// A spell's "another target" can't choose what its earlier target chose (see
/// [CR 115.3](https://yawgatog.com/resources/magic-rules/#R1153)): "If the spell or ability
/// uses the word "target" in multiple places, the same object or player can be chosen once for
/// each instance of the word "target" (as long as it fits the targeting criteria)." Bond of
/// Passion takes the opponent's only creature, so its 2 damage goes to a player: the damage
/// target offers the two players and no creature.
pub const DISTINCT_TARGETS: &[Scenario] =
    &[
        Scenario::new("Bond of Passion's damage can't go to the creature it takes")
            .hand(P0, &[names::BOND_OF_PASSION])
            .permanents(P0, &[Permanent::new(names::MOUNTAIN); 6])
            .battlefield(P1, &[props::VANILLA.card])
            .library(P0, &[names::MOUNTAIN])
            .library(P1, &[names::MOUNTAIN])
            .actions(&[
                ME.casts(names::BOND_OF_PASSION),
                ME.deciding(DecisionKind::Target, 2),
                ME.targets_player(THEM),
                Resolve,
                ME.controls(props::VANILLA.card, 1),
                THEM.life(18),
                ME.life(20),
            ]),
    ];

/// The Legend of Yangchen resolves its first chapter against an opponent with two permanents to
/// choose from and a creature whose mana value is too low.
const fn yangchen(title: &'static str) -> Scenario {
    Scenario::new(title)
        .interaction(&[
            names::SERRA_ANGEL,
            names::AIR_ELEMENTAL,
            names::GRIZZLY_BEARS,
        ])
        .battlefield(P0, &[names::PLAINS; 5])
        .hand(P0, &[names::THE_LEGEND_OF_YANGCHEN])
        .battlefield(
            P1,
            &[
                names::SERRA_ANGEL,
                names::AIR_ELEMENTAL,
                names::GRIZZLY_BEARS,
            ],
        )
}

/// "Starting with you, each player chooses up to one permanent ... Exile those permanents": the
/// controller chooses first even on another player's turn, a choice the card puts in place of
/// the usual order ([CR 101.4](https://yawgatog.com/resources/magic-rules/#R1014)): "the active
/// player (the player whose turn it is) makes any choices required, then the next player in turn
/// order". "Then the actions happen simultaneously." Two players may choose the same permanent.
pub const STARTING_WITH_YOU: &[Scenario] = &[
    yangchen("Each player's chosen permanent is exiled").actions(&[
        ME.casts(names::THE_LEGEND_OF_YANGCHEN),
        Resolve,
        Resolve,
        ME.yes(),
        ME.picks(names::SERRA_ANGEL),
        THEM.yes(),
        THEM.picks(names::AIR_ELEMENTAL),
        THEM.has(Zone::Exile, names::SERRA_ANGEL, 1),
        THEM.has(Zone::Exile, names::AIR_ELEMENTAL, 1),
        THEM.controls(names::GRIZZLY_BEARS, 1),
    ]),
    yangchen("Both players choose the same permanent").actions(&[
        ME.casts(names::THE_LEGEND_OF_YANGCHEN),
        Resolve,
        Resolve,
        ME.yes(),
        ME.picks(names::SERRA_ANGEL),
        THEM.yes(),
        THEM.picks(names::SERRA_ANGEL),
        THEM.has(Zone::Exile, names::SERRA_ANGEL, 1),
        THEM.controls(names::AIR_ELEMENTAL, 1),
    ]),
    yangchen("The Saga's controller chooses first on the opponent's turn")
        .interaction(&[
            names::SERRA_ANGEL,
            names::AIR_ELEMENTAL,
            names::GRIZZLY_BEARS,
            names::VEDALKEN_ORRERY,
        ])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                names::VEDALKEN_ORRERY,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .actions(&[
            ME.casts(names::THE_LEGEND_OF_YANGCHEN),
            Resolve,
            Resolve,
            ME.yes(),
            ME.picks(names::SERRA_ANGEL),
            THEM.no(),
            THEM.has(Zone::Exile, names::SERRA_ANGEL, 1),
            THEM.controls(names::AIR_ELEMENTAL, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::ELITE_SPELLBINDER, SCENARIOS),
    (names::WRATH_OF_THE_SKIES, PAY_ANY_COUNTERS),
    (names::OVERWHELMING_SURGE, MODE_RANGE),
    (names::BOND_OF_PASSION, DISTINCT_TARGETS),
    (names::THE_LEGEND_OF_YANGCHEN, STARTING_WITH_YOU),
];
