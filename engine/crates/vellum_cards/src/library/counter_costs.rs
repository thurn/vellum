//! Costs paid with a player's own counters as an effect resolves: an optional payment of as many as
//! an amount says, and a payment that stops what an effect would do. Then the activation costs of
//! two cards that take something from several permanents: X counters from among creatures, and
//! three lands returned to hand.

use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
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

const RETRIBUTION: &str = names::RETRIBUTION_OF_THE_ANCIENTS;
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;
const ELK: &str = props::VANILLA.card;
const PLUS: CounterKind = CounterKind::PlusOne;

const THEIR_WOLF: &[Permanent] = &[Permanent::new(WOLF).counters(PLUS, 1)];

/// Player 0 has Retribution of the Ancients and `permanents`, and player 1 has a 3/3 with a +1/+1
/// counter, which only its own controller could remove for a cost.
const fn retribution(name: &'static str, permanents: &'static [Permanent]) -> Scenario {
    Scenario::new(name)
        .battlefield(P0, &[RETRIBUTION])
        .permanents(P0, permanents)
        .permanents(P1, THEIR_WOLF)
}

/// "{B}, Remove X +1/+1 counters from among creatures you control". X is announced before the
/// target and the payment ([CR 602.2b], which applies [CR 601.2b] to an ability), and is no more
/// than the counters its player's creatures have together ([CR 118.3]): "A player can't pay a cost
/// without having the necessary resources to pay it fully."
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
/// [CR 601.2b]: https://yawgatog.com/resources/magic-rules/#R6012b
/// [CR 602.2b]: https://yawgatog.com/resources/magic-rules/#R6022b
pub const X_AMONG_CREATURES: &[Scenario] = &[
    retribution(
        "X counters come from two creatures of the player who pays",
        &[
            Permanent::new(names::SWAMP),
            Permanent::new(BEARS).counters(PLUS, 2),
            Permanent::new(ELK).counters(PLUS, 2),
        ],
    )
    .actions(&[
        ME.activates(RETRIBUTION, 0),
        ME.deciding(DecisionKind::X, 5),
        ME.x(3),
        ME.targets(WOLF),
        ME.picks(BEARS),
        ME.picks(ELK),
        ME.picks(BEARS),
        ME.counters(BEARS, PLUS, 0),
        ME.counters(ELK, PLUS, 1),
        Resolve,
        THEM.pt(WOLF, 1, 1),
        THEM.counters(WOLF, PLUS, 1),
    ]),
    retribution(
        "One creature gives as many of the X counters as it has",
        &[
            Permanent::new(names::SWAMP),
            Permanent::new(BEARS).counters(PLUS, 3),
        ],
    )
    .actions(&[
        ME.activates(RETRIBUTION, 0),
        ME.deciding(DecisionKind::X, 4),
        ME.x(3),
        ME.targets(WOLF),
        ME.pt(BEARS, 2, 2),
        Resolve,
        THEM.pt(WOLF, 1, 1),
    ]),
    retribution(
        "An X of 0 leaves every counter where it is",
        &[
            Permanent::new(names::SWAMP),
            Permanent::new(BEARS).counters(PLUS, 2),
        ],
    )
    .actions(&[
        ME.activates(RETRIBUTION, 0),
        ME.x(0),
        ME.targets(WOLF),
        ME.tapped(names::SWAMP, 1),
        ME.counters(BEARS, PLUS, 2),
        Resolve,
        THEM.pt(WOLF, 4, 4),
    ]),
    retribution(
        "With no counters to remove X is 0 and is not asked for",
        &[Permanent::new(names::SWAMP), Permanent::new(BEARS)],
    )
    .actions(&[
        ME.activates(RETRIBUTION, 0),
        ME.targets(WOLF),
        stack(1),
        ME.tapped(names::SWAMP, 1),
        Resolve,
        THEM.pt(WOLF, 4, 4),
    ]),
    // The Altar has to take a creature for the {B}, and mana abilities come before the counters
    // are removed (see CR 601.2g), so the counters of the creature it takes are gone.
    retribution(
        "A creature sacrificed for the mana gives none of the X counters",
        &[
            Permanent::new(names::PHYREXIAN_ALTAR),
            Permanent::new(BEARS).counters(PLUS, 2),
            Permanent::new(ELK).counters(PLUS, 1),
        ],
    )
    .interaction(&[names::PHYREXIAN_ALTAR])
    .actions(&[
        ME.activates(RETRIBUTION, 0),
        ME.deciding(DecisionKind::X, 3),
        ME.x(2),
        ME.targets(WOLF),
        ME.has(Zone::Graveyard, ELK, 1),
        ME.counters(BEARS, PLUS, 0),
        Resolve,
        THEM.pt(WOLF, 2, 2),
    ]),
    retribution(
        "The X removed still counts once the enchantment has left",
        &[
            Permanent::new(names::SWAMP),
            Permanent::new(BEARS).counters(PLUS, 2),
        ],
    )
    .battlefield(P1, &[names::ISLAND; 3])
    .hand(P1, &[REMOVAL])
    .actions(&[
        ME.activates(RETRIBUTION, 0),
        ME.x(2),
        ME.targets(WOLF),
        THEM.casts(REMOVAL),
        THEM.targets(RETRIBUTION),
        // The return, and then the ability with nothing left to answer it.
        Resolve,
        stack(0),
        ME.has(Zone::Hand, RETRIBUTION, 1),
        THEM.pt(WOLF, 2, 2),
    ]),
    retribution(
        "The counters stay paid when the target leaves in response",
        &[
            Permanent::new(names::SWAMP),
            Permanent::new(BEARS).counters(PLUS, 2),
            Permanent::new(THOPTER),
        ],
    )
    .battlefield(P1, &[names::ISLAND; 3])
    .hand(P1, &[REMOVAL])
    .actions(&[
        ME.activates(RETRIBUTION, 0),
        ME.x(1),
        ME.targets(THOPTER),
        THEM.casts(REMOVAL),
        THEM.targets(THOPTER),
        Resolve,
        stack(0),
        ME.has(Zone::Hand, THOPTER, 1),
        ME.counters(BEARS, PLUS, 1),
        THEM.pt(WOLF, 4, 4),
    ]),
];

const PEARL: &str = names::PEARL_LAKE_ANCIENT;
const TRICKERY: &str = names::POLITICAL_TRICKERY;

/// "Return three lands you control to their owner's hand: Return this creature to its owner's
/// hand." The lands are gone before anyone can respond ([CR 601.2h]): "The player pays the total
/// cost."
///
/// [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h
pub const THREE_LANDS: &[Scenario] = &[
    Scenario::new("Three chosen lands are in hand before the creature is returned")
        .battlefield(
            P0,
            &[
                PEARL,
                names::ISLAND,
                names::FOREST,
                names::PLAINS,
                names::SWAMP,
            ],
        )
        .actions(&[
            ME.activates(PEARL, 2),
            ME.picks(names::ISLAND),
            ME.picks(names::FOREST),
            ME.picks(names::SWAMP),
            ME.has_cards(Zone::Hand, 3),
            ME.controls(names::PLAINS, 1),
            ME.controls(PEARL, 1),
            stack(1),
            Resolve,
            ME.has(Zone::Hand, PEARL, 1),
        ]),
    Scenario::new("Two lands can't pay for returning three")
        .battlefield(P0, &[PEARL, names::ISLAND, names::ISLAND])
        // The land in hand keeps player 0's priority a decision.
        .hand(P0, &[names::ISLAND])
        .battlefield(P1, &[names::ISLAND])
        .actions(&[ME.can_activate(PEARL, false)]),
    // Political Trickery exchanges an Island for player 1's Forest.
    Scenario::new("A land that another player owns pays and goes to its owner's hand")
        .interaction(&[TRICKERY])
        .battlefield(P0, &[PEARL, names::ISLAND, names::ISLAND, names::ISLAND])
        .hand(P0, &[TRICKERY])
        .battlefield(P1, &[names::FOREST])
        .actions(&[
            ME.casts(TRICKERY),
            Resolve,
            Resolve,
            ME.controls(names::FOREST, 1),
            ME.activates(PEARL, 2),
            ME.picks(names::ISLAND),
            ME.picks(names::FOREST),
            ME.has(Zone::Hand, names::ISLAND, 2),
            THEM.has(Zone::Hand, names::FOREST, 1),
            THEM.controls(names::ISLAND, 1),
            Resolve,
            ME.has(Zone::Hand, PEARL, 1),
        ]),
    Scenario::new("The lands stay in hand when the creature leaves in response")
        .battlefield(P0, &[PEARL, names::SWAMP, names::SWAMP, names::SWAMP])
        .battlefield(P1, &[names::ISLAND; 3])
        .hand(P1, &[REMOVAL])
        .actions(&[
            ME.activates(PEARL, 2),
            THEM.casts(REMOVAL),
            // The return of the creature, and then the ability with nothing left to answer it.
            Resolve,
            stack(0),
            ME.has(Zone::Hand, names::SWAMP, 3),
            ME.has(Zone::Hand, PEARL, 1),
            ME.controls(PEARL, 0),
        ]),
];

const MAGISTRATE: &str = names::MAGNANIMOUS_MAGISTRATE;

/// Player 0 sends their own Elk, mana value 2, back to its owner's graveyard with Lightning Bolt
/// while Magnanimous Magistrate has `reprieve` counters.
const fn reprieved(name: &'static str, reprieve: &'static [Permanent]) -> Scenario {
    Scenario::new(name)
        .permanents(P0, reprieve)
        .battlefield(P0, &[ELK, names::MOUNTAIN])
        .hand(P0, &[names::LIGHTNING_BOLT])
        .interaction(&[names::LIGHTNING_BOLT])
}

/// "You may remove that many counters" asks for as many as the amount says, and a permanent with
/// fewer can't pay ([CR 118.3]): "A player can't pay a cost without having the necessary resources
/// to pay it fully."
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
pub const MAY_REMOVE_AMOUNT: &[Scenario] = &[
    reprieved(
        "Removing as many counters as the mana value returns the creature",
        &[Permanent::new(MAGISTRATE).counters(CounterKind::Reprieve, 2)],
    )
    .actions(&[
        ME.casts(names::LIGHTNING_BOLT),
        ME.targets(ELK),
        Resolve,
        Resolve,
        ME.yes(),
        ME.controls(ELK, 1),
        ME.counters(MAGISTRATE, CounterKind::Reprieve, 0),
    ]),
    reprieved(
        "A permanent with too few counters to remove asks nothing",
        &[Permanent::new(MAGISTRATE).counters(CounterKind::Reprieve, 1)],
    )
    .actions(&[
        ME.casts(names::LIGHTNING_BOLT),
        ME.targets(ELK),
        Resolve,
        Resolve,
        stack(0),
        ME.has(Zone::Graveyard, ELK, 1),
        ME.counters(MAGISTRATE, CounterKind::Reprieve, 1),
    ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (DRAKE, UNLESS_AMOUNT),
    (AWAKE, MAY_PAY_AMOUNT),
    (JELLYFISH, UNLESS_COUNTERS),
    (PRISON, UNLESS_SACRIFICED),
    (RETRIBUTION, X_AMONG_CREATURES),
    (PEARL, THREE_LANDS),
    (MAGISTRATE, MAY_REMOVE_AMOUNT),
];
