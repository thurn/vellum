//! Modified creatures ([CR 700.9]): "A permanent is modified if it has one or more counters on
//! it (see rule 122), if it is equipped (see rule 301.5), or if it is enchanted by an Aura that
//! is controlled by that permanent's controller (see rule 303.4)." And multicolored ones
//! ([CR 105.2b]): "A multicolored object is two or more of the five colors."
//! And a creature that changes by the counters on it or on others, or that keeps them as an effect
//! makes it something else ([CR 613.4c]): "Layer 7c: Effects and counters that modify power
//! and/or toughness (but don't set power and/or toughness to a specific number or value) are
//! applied."
//!
//! [CR 613.4c]: https://yawgatog.com/resources/magic-rules/#R6134c
//! [CR 105.2b]: https://yawgatog.com/resources/magic-rules/#R1052b
//! [CR 700.9]: https://yawgatog.com/resources/magic-rules/#R7009

use vellum_engine::card::{Colors, Subtype};
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

const KODAMA: &str = names::KODAMA_OF_THE_WEST_TREE;
const SCIMITAR: &str = props::EQUIPMENT.card;
/// A 2/1, 3/2 when equipped.
const ATTACKER: &str = props::VANILLA.card;
/// A 3/1 to block it, which takes lethal damage from 1.
const BLOCKER: &str = props::FLIER.card;

/// Kodama of the West Tree gives trample to a creature equipped with Leonin Scimitar, which
/// then tramples over a 3/1 blocker for 2, and its combat damage to the player fetches a basic
/// land tapped. Unequipped, the same creature has no trample and deals the player nothing.
pub const MODIFIED: &[Scenario] = &[
    Scenario::new("Kodama of the West Tree gives an equipped creature trample and fetches a land")
        .battlefield(P0, &[KODAMA, SCIMITAR, ATTACKER, names::PLAINS])
        .battlefield(P1, &[BLOCKER])
        .library(P0, &[names::FOREST, names::ISLAND])
        .actions(&[
            ME.activates(SCIMITAR, 1),
            ME.targets(ATTACKER),
            Resolve,
            ME.pt(ATTACKER, 3, 2),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ATTACKER),
            ME.done_attacking(),
            THEM.chooses(DecisionKind::Blocker, BLOCKER),
            // The trigger's search, as it resolves in the combat damage step.
            ME.picks_up_to(names::FOREST),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(18),
            THEM.has(Zone::Graveyard, BLOCKER, 1),
            ME.tapped(names::FOREST, 1),
        ]),
    Scenario::new("Kodama of the West Tree gives an unmodified creature no trample")
        .battlefield(P0, &[KODAMA, SCIMITAR, ATTACKER, names::PLAINS])
        .battlefield(P1, &[BLOCKER])
        .library(P0, &[names::FOREST, names::ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ATTACKER),
            ME.done_attacking(),
            THEM.chooses(DecisionKind::Blocker, BLOCKER),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(20),
            ME.controls(names::FOREST, 0),
        ]),
];

/// Glass of the Guildpact pumps a green and white creature and not a green one.
pub const MULTICOLORED: &[Scenario] =
    &[
        Scenario::new("Glass of the Guildpact pumps a two-color creature and not a one-color one")
            .battlefield(
                P0,
                &[
                    names::GLASS_OF_THE_GUILDPACT,
                    props::GREEN_WHITE_CREATURE.card,
                    props::GREEN_CREATURE.card,
                ],
            )
            .actions(&[
                ME.pt(props::GREEN_WHITE_CREATURE.card, 4, 4),
                ME.pt(props::GREEN_CREATURE.card, 2, 2),
            ]),
    ];

const GLEAM: &str = names::GLEAM_OF_AUTHORITY;
const DANCE: &str = names::DANCE_OF_THE_SKYWISE;
const MYTH: &str = names::MYTH_REALIZED;
/// A green and white 3/3 Wolf.
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;
/// A green 2/2 Bear.
const BEAR: &str = props::GREEN_CREATURE.card;
/// A 3/1 flier.
const FLIER: &str = props::FLIER.card;

/// Gleam of Authority counts each +1/+1 counter on the creatures its controller controls other
/// than the enchanted one, and gives bolster to the enchanted creature's controller.
pub const COUNTERS_ON_OTHERS: &[Scenario] = &[
    Scenario::new("Gleam of Authority counts every +1/+1 counter on your other creatures")
        .hand(P0, &[GLEAM])
        .battlefield(P0, &[names::PLAINS, names::PLAINS, names::PLAINS])
        .permanents(
            P0,
            &[
                Permanent::new(WOLF).counters(CounterKind::PlusOne, 1),
                Permanent::new(FLIER).counters(CounterKind::PlusOne, 1),
            ],
        )
        .permanents(
            P1,
            &[Permanent::new(BEAR).counters(CounterKind::PlusOne, 3)],
        )
        .actions(&[
            ME.casts(GLEAM),
            ME.targets(WOLF),
            Resolve,
            // Its own counter once, and one for the counter on the flier.
            ME.pt(WOLF, 5, 5),
            ME.activates_granted(WOLF, 0),
            Resolve,
            // Bolster puts a second counter on the flier.
            ME.counters(FLIER, CounterKind::PlusOne, 2),
            ME.pt(WOLF, 6, 6),
        ]),
    Scenario::new("Gleam of Authority on an opponent's creature lets that opponent bolster")
        // The instant is something to do while the bolster ability is on the stack.
        .hand(P0, &[GLEAM, props::REGENERATION.card])
        .battlefield(P0, &[names::PLAINS, names::PLAINS, names::PLAINS])
        .permanents(
            P0,
            &[Permanent::new(FLIER).counters(CounterKind::PlusOne, 2)],
        )
        .battlefield(P1, &[names::PLAINS])
        .permanents(
            P1,
            &[Permanent::new(BEAR).counters(CounterKind::PlusOne, 1)],
        )
        .actions(&[
            ME.casts(GLEAM),
            ME.targets(BEAR),
            Resolve,
            THEM.pt(BEAR, 5, 5),
            ME.passes(),
            THEM.activates_granted(BEAR, 0),
            Resolve,
            ME.counters(FLIER, CounterKind::PlusOne, 2),
            THEM.counters(BEAR, CounterKind::PlusOne, 2),
            THEM.pt(BEAR, 6, 6),
        ]),
    Scenario::new("Gleam of Authority leaves out the creature it moves to")
        .hand(P0, &[GLEAM, names::AURA_FINESSE])
        .battlefield(
            P0,
            &[names::PLAINS, names::PLAINS, names::ISLAND, names::ISLAND],
        )
        .permanents(
            P0,
            &[
                Permanent::new(WOLF).counters(CounterKind::PlusOne, 1),
                Permanent::new(FLIER).counters(CounterKind::PlusOne, 2),
            ],
        )
        .actions(&[
            ME.casts(GLEAM),
            ME.targets(WOLF),
            Resolve,
            ME.pt(WOLF, 6, 6),
            ME.casts(names::AURA_FINESSE),
            ME.targets(FLIER),
            Resolve,
            ME.pt(WOLF, 4, 4),
            ME.pt(FLIER, 6, 4),
        ])
        .interaction(&[names::AURA_FINESSE]),
];

/// Dance of the Skywise replaces a creature's color, creature types, abilities and base power and
/// toughness, and leaves its counters.
pub const BECOMES_ANOTHER_CREATURE: &[Scenario] = &[Scenario::new(
    "Dance of the Skywise makes a creature with a counter a 5/5 until end of turn",
)
.hand(P0, &[DANCE])
.at(1, P0, TurnStep::PostcombatMain)
.battlefield(P0, &[names::ISLAND, names::ISLAND])
.permanents(
    P0,
    &[Permanent::new(WOLF).counters(CounterKind::PlusOne, 1)],
)
.actions(&[
    // The only creature is the target.
    ME.casts(DANCE),
    Resolve,
    ME.pt(WOLF, 5, 5),
    ME.colored(Zone::Battlefield, WOLF, Colors::BLUE),
    ME.has_subtype(WOLF, Subtype::Dragon, true),
    ME.has_subtype(WOLF, Subtype::Illusion, true),
    ME.has_subtype(WOLF, Subtype::Wolf, false),
    advance_to(2, TurnStep::Upkeep),
    ME.pt(WOLF, 4, 4),
    ME.has_subtype(WOLF, Subtype::Dragon, false),
    ME.has_subtype(WOLF, Subtype::Wolf, true),
])];

const SEVEN_PLAINS: &[&str] = &[
    MYTH,
    names::PLAINS,
    names::PLAINS,
    names::PLAINS,
    names::PLAINS,
    names::PLAINS,
    names::PLAINS,
    names::PLAINS,
];

/// Eight lands, so that no payment for a white cost takes the last Island.
const LANDS: &[&str] = &[
    MYTH,
    names::PLAINS,
    names::PLAINS,
    names::PLAINS,
    names::PLAINS,
    names::ISLAND,
    names::ISLAND,
    names::ISLAND,
    names::ISLAND,
];

/// The ability that Myth Realized gives itself reads its lore counters each time, until the turn
/// ends or it loses its abilities.
pub const SIZED_BY_LORE: &[Scenario] = &[
    Scenario::new("Myth Realized grows with each lore counter while it is a creature")
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, SEVEN_PLAINS)
        .actions(&[
            ME.activates(MYTH, 1),
            Resolve,
            ME.creature(MYTH, false),
            ME.activates(MYTH, 2),
            Resolve,
            ME.creature(MYTH, true),
            ME.has_subtype(MYTH, Subtype::Monk, true),
            ME.has_subtype(MYTH, Subtype::Avatar, true),
            ME.pt(MYTH, 1, 1),
            ME.activates(MYTH, 1),
            Resolve,
            ME.pt(MYTH, 2, 2),
            advance_to(2, TurnStep::Upkeep),
            ME.creature(MYTH, false),
            ME.counters(MYTH, CounterKind::Lore, 2),
        ]),
    Scenario::new("Myth Realized that loses its abilities no longer counts lore counters")
        .at(1, P0, TurnStep::PostcombatMain)
        .hand(P0, &[DANCE])
        .battlefield(P0, LANDS)
        .actions(&[
            ME.activates(MYTH, 1),
            Resolve,
            ME.activates(MYTH, 2),
            Resolve,
            ME.casts(DANCE),
            // The trigger on casting a noncreature spell.
            Resolve,
            ME.pt(MYTH, 2, 2),
            Resolve,
            ME.pt(MYTH, 4, 4),
            ME.has_subtype(MYTH, Subtype::Monk, false),
            ME.has_subtype(MYTH, Subtype::Dragon, true),
            ME.can_activate(MYTH, false),
        ])
        .interaction(&[DANCE]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::KODAMA_OF_THE_WEST_TREE, MODIFIED),
    (names::GLASS_OF_THE_GUILDPACT, MULTICOLORED),
    (names::GLEAM_OF_AUTHORITY, COUNTERS_ON_OTHERS),
    (names::DANCE_OF_THE_SKYWISE, BECOMES_ANOTHER_CREATURE),
    (names::MYTH_REALIZED, SIZED_BY_LORE),
];
