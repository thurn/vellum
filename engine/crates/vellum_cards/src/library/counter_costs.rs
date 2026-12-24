//! Costs paid with a player's own counters as an effect resolves: an optional payment of as many as
//! an amount says, and a payment that stops what an effect would do.

use vellum_engine::state::CounterKind;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{Action, Counters, ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const DRAKE: &str = names::VOLATILE_STORMDRAKE;
const AWAKE: &str = names::JOLTED_AWAKE;
const JELLYFISH: &str = names::ELECTROZOA;
const PRISON: &str = names::STATIC_PRISON;
const THOPTER: &str = props::COLORLESS_CREATURE.card;
const BEARS: &str = props::GREEN_CREATURE.card;
const REMOVAL: &str = props::REMOVAL.card;

const TWO_ENERGY: &[Counters] = &[Counters {
    kind: CounterKind::Energy,
    count: 2,
}];

const fn has_energy(count: u32) -> Action {
    ME.player_counters(CounterKind::Energy, count)
}

/// Player 0 casts Volatile Stormdrake against player 1's Grizzly Bears, of mana value 2.
const fn exchange(name: &'static str) -> Scenario {
    Scenario::new(name)
        .battlefield(P0, &[names::ISLAND; 2])
        .hand(P0, &[DRAKE])
        .battlefield(P1, &[BEARS])
}

/// "Sacrifice that creature unless you pay an amount of {E} equal to its mana value" asks for the
/// creature's mana value as the ability resolves ([CR 118.12a]): "This means the same thing as “[A
/// player may do something else]. If [that player doesn’t], [do something].”"
///
/// [CR 118.12a]: https://yawgatog.com/resources/magic-rules/#R11812a
pub const UNLESS_AMOUNT: &[Scenario] = &[
    exchange("Paying energy equal to its mana value keeps the exchanged creature").actions(&[
        ME.casts(DRAKE),
        Resolve,
        Resolve,
        ME.yes(),
        has_energy(2),
        ME.controls(BEARS, 1),
        THEM.controls(DRAKE, 1),
    ]),
    exchange("Declining to pay energy sacrifices the exchanged creature").actions(&[
        ME.casts(DRAKE),
        Resolve,
        Resolve,
        ME.no(),
        has_energy(4),
        ME.controls(BEARS, 0),
        THEM.has(Zone::Graveyard, BEARS, 1),
        THEM.controls(DRAKE, 1),
    ]),
    exchange("A failed exchange gives no energy and asks for none")
        .battlefield(P1, &[BEARS, names::ISLAND, names::ISLAND, names::ISLAND])
        .hand(P1, &[REMOVAL])
        .actions(&[
            ME.casts(DRAKE),
            Resolve,
            ME.passes(),
            THEM.casts(REMOVAL),
            Resolve,
            stack(0),
            has_energy(0),
            THEM.controls(BEARS, 1),
        ]),
];

/// Player 0 casts Jolted Awake with `graveyard` to return a card from.
const fn awake(name: &'static str, graveyard: &'static [&'static str]) -> Scenario {
    Scenario::new(name)
        .battlefield(P0, &[names::PLAINS])
        .hand(P0, &[AWAKE])
        .graveyard(P0, graveyard)
}

/// "You may pay an amount of {E} equal to that card's mana value." An amount of 0 is asked for as
/// any other is ([CR 118.5]): "Even though such a cost requires no resources, it’s not
/// automatically paid."
///
/// [CR 118.5]: https://yawgatog.com/resources/magic-rules/#R1185
pub const MAY_PAY_AMOUNT: &[Scenario] = &[
    awake(
        "Energy equal to a card's mana value returns it to the battlefield",
        &[BEARS],
    )
    .actions(&[
        ME.casts(AWAKE),
        ME.target_count(1),
        Resolve,
        ME.yes(),
        has_energy(0),
        ME.controls(BEARS, 1),
    ]),
    awake(
        "A payment of no energy for a card of mana value 0 can be declined",
        &[THOPTER],
    )
    .actions(&[
        ME.casts(AWAKE),
        ME.target_count(1),
        Resolve,
        ME.no(),
        has_energy(2),
        ME.has(Zone::Graveyard, THOPTER, 1),
    ]),
    awake("With no target there is no payment to make", &[BEARS]).actions(&[
        ME.casts(AWAKE),
        ME.target_count(0),
        Resolve,
        stack(0),
        has_energy(2),
        ME.has(Zone::Graveyard, BEARS, 1),
    ]),
];

/// Player 0 has Electrozoa and `counters` as their next turn comes.
const fn jellyfish(name: &'static str, counters: &'static [Counters]) -> Scenario {
    Scenario::new(name)
        .battlefield(P0, &[JELLYFISH])
        .at(2, P1, TurnStep::End)
        .player_counters(P0, counters)
}

/// "Tap this creature unless you pay {E}." A player with less energy isn't asked ([CR 118.3]): "A
/// player can't pay a cost without having the necessary resources to pay it fully."
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
pub const UNLESS_COUNTERS: &[Scenario] = &[
    jellyfish("Paying an energy keeps the creature untapped", TWO_ENERGY).actions(&[
        advance_to(3, TurnStep::PrecombatMain),
        Resolve,
        ME.yes(),
        has_energy(1),
        ME.tapped(JELLYFISH, 0),
    ]),
    jellyfish("Declining to pay an energy taps the creature", TWO_ENERGY).actions(&[
        advance_to(3, TurnStep::PrecombatMain),
        Resolve,
        ME.no(),
        has_energy(2),
        ME.tapped(JELLYFISH, 1),
    ]),
    jellyfish("A player with no energy isn't asked for one", &[]).actions(&[
        advance_to(3, TurnStep::PrecombatMain),
        Resolve,
        stack(0),
        ME.tapped(JELLYFISH, 1),
    ]),
];

/// A payment that keeps a permanent from being sacrificed, each turn until the energy runs out.
pub const UNLESS_SACRIFICED: &[Scenario] =
    &[
        Scenario::new("An exiled creature returns once no energy is paid")
            .battlefield(P0, &[names::PLAINS])
            .hand(P0, &[PRISON])
            .battlefield(P1, &[BEARS])
            .actions(&[
                ME.casts(PRISON),
                Resolve,
                Resolve,
                has_energy(2),
                THEM.has(Zone::Exile, BEARS, 1),
                advance_to(3, TurnStep::PrecombatMain),
                Resolve,
                ME.no(),
                ME.has(Zone::Graveyard, PRISON, 1),
                THEM.controls(BEARS, 1),
            ]),
    ];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (DRAKE, UNLESS_AMOUNT),
    (AWAKE, MAY_PAY_AMOUNT),
    (JELLYFISH, UNLESS_COUNTERS),
    (PRISON, UNLESS_SACRIFICED),
];
