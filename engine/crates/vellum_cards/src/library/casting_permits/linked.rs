//! Casting some of the cards exiled with a permanent ([`vellum_card::Governed::LinkedCast`]): for
//! three counters from among creatures beside a spell's other costs, and once each turn for nothing
//! up to a mana value that is counted as the spell is cast ([CR 607.2a]).
//!
//! [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a

use vellum_card::{Castings, FaceIx};
use vellum_engine::state::CounterKind;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

pub(super) const DAWNHAND: &str = names::DAWNHAND_DISSIDENT;
pub(super) const MARALEN: &str = names::MARALEN_FAE_ASCENDANT;
const ELVES: &str = names::LLANOWAR_ELVES;
const BEAR: &str = props::GREEN_CREATURE.card;
const ELK: &str = props::VANILLA.card;
const FLIER: &str = props::FLIER.card;
/// A creature that costs {0}, so that its owner has something to do.
const THOPTER: &str = props::COLORLESS_CREATURE.card;
const PLUS: CounterKind = CounterKind::PlusOne;

/// Player 0 casts `card` with `costs`.
const fn casts_with(card: &'static str, costs: Castings) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs,
    }
}

/// Whether player 0 is offered a cast of `card` from exile.
const fn castable(card: &'static str, available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: P0,
        zone: Zone::Exile,
        card,
        available,
    })
}

pub(super) const FOR_COUNTERS: &[Scenario] = &[
    Scenario::new(
        "Dawnhand Dissident takes three counters from two creatures for a creature spell",
    )
    .permanents(
        P0,
        &[
            Permanent::new(DAWNHAND).exiled_with(&[BEAR]),
            Permanent::new(ELK).counters(PLUS, 2),
            Permanent::new(FLIER).counters(PLUS, 2),
        ],
    )
    .battlefield(P0, &[names::FOREST, names::FOREST])
    .actions(&[
        casts_with(BEAR, Castings::NONE.with_added_way(0)),
        ME.picks(ELK),
        ME.picks(ELK),
        // No other creature has counters left, so the flier gives the third.
        ME.counters(ELK, PLUS, 0),
        ME.counters(FLIER, PLUS, 1),
        ME.tapped(names::FOREST, 2),
        Resolve,
        ME.controls(BEAR, 1),
    ]),
    Scenario::new("Two counters in all don't pay for a spell exiled with Dawnhand Dissident")
        .permanents(
            P0,
            &[
                Permanent::new(DAWNHAND).exiled_with(&[BEAR]),
                Permanent::new(ELK).counters(PLUS, 1),
                Permanent::new(FLIER).counters(PLUS, 1),
            ],
        )
        .permanents(P1, &[Permanent::new(ELK).counters(PLUS, 3)])
        .battlefield(P0, &[names::FOREST, names::FOREST])
        .hand(P0, &[THOPTER])
        .actions(&[castable(BEAR, false)]),
    Scenario::new("Dawnhand Dissident casts no opponent's card that it exiled")
        .permanents(
            P0,
            &[
                Permanent::new(DAWNHAND).exiled_with(&[BEAR]),
                Permanent::new(ELK).counters(PLUS, 5),
            ],
        )
        .battlefield(P0, &[names::FOREST, names::FOREST])
        .hand(P0, &[THOPTER])
        .graveyard(P1, &[FLIER])
        .actions(&[
            ME.activates(DAWNHAND, 1),
            // Two -1/-1 counters take two of the five +1/+1 counters with them.
            ME.picks(ELK),
            Resolve,
            THEM.has(Zone::Exile, FLIER, 1),
            castable(BEAR, true),
            castable(FLIER, false),
        ]),
    Scenario::new("Dawnhand Dissident casts a creature card that its own ability exiled")
        .permanents(
            P0,
            &[
                Permanent::new(DAWNHAND),
                Permanent::new(ELK).counters(PLUS, 5),
            ],
        )
        .battlefield(P0, &[names::FOREST, names::FOREST])
        .graveyard(P0, &[BEAR])
        .actions(&[
            ME.activates(DAWNHAND, 1),
            ME.picks(ELK),
            Resolve,
            ME.has(Zone::Exile, BEAR, 1),
            casts_with(BEAR, Castings::NONE.with_added_way(0)),
            Resolve,
            ME.controls(BEAR, 1),
        ]),
];

pub(super) const FREE_ONCE: &[Scenario] = &[
    Scenario::new(
        "Maralen casts one exiled spell for nothing up to the number of Elves and Faeries",
    )
    .interaction(&[ELVES])
    .battlefield(P0, FIVE_LANDS)
    .hand(P0, &[MARALEN, THOPTER])
    .library(P0, &[names::ISLAND; 2])
    .library(
        P1,
        &[
            ELVES,
            BEAR,
            names::FOREST,
            names::MEMNITE,
            names::ISLAND,
            names::ISLAND,
        ],
    )
    .actions(&[
        ME.casts(MARALEN),
        Resolve,
        Resolve,
        THEM.has_cards(Zone::Exile, 2),
        // Maralen is an Elf and a Faerie, and is counted once.
        castable(BEAR, false),
        casts_with(ELVES, Castings::FREE),
        Resolve,
        ME.controls(ELVES, 1),
        Resolve,
        THEM.has_cards(Zone::Exile, 3),
        // The Elves raised the limit to 2, and the one spell of the turn is cast.
        castable(BEAR, false),
        castable(names::MEMNITE, false),
    ]),
    Scenario::new("Maralen's limit is counted as the spell is cast")
        .interaction(&[ELVES])
        .battlefield(P0, FIVE_LANDS_AND_ELVES)
        .hand(P0, &[MARALEN, THOPTER])
        .library(P0, &[names::ISLAND; 2])
        .library(P1, &[BEAR, names::FOREST, names::ISLAND, names::ISLAND])
        .actions(&[
            ME.casts(MARALEN),
            Resolve,
            Resolve,
            casts_with(BEAR, Castings::FREE),
            Resolve,
            ME.controls(BEAR, 1),
            // The land card is not cast, so it stays.
            THEM.has(Zone::Exile, names::FOREST, 1),
        ]),
    Scenario::new("Maralen casts nothing that she exiled on an earlier turn")
        .battlefield(P0, FIVE_LANDS)
        .hand(P0, &[MARALEN, THOPTER])
        .library(P0, &[names::ISLAND; 2])
        .library(P1, &[names::MEMNITE, BEAR, names::ISLAND, names::ISLAND])
        .actions(&[
            ME.casts(MARALEN),
            Resolve,
            Resolve,
            castable(names::MEMNITE, true),
            advance_to(3, TurnStep::PrecombatMain),
            castable(names::MEMNITE, false),
        ]),
];

const FIVE_LANDS: &[&str] = &[
    names::SWAMP,
    names::FOREST,
    names::ISLAND,
    names::ISLAND,
    names::ISLAND,
];
const FIVE_LANDS_AND_ELVES: &[&str] = &[
    ELVES,
    names::SWAMP,
    names::FOREST,
    names::ISLAND,
    names::ISLAND,
    names::ISLAND,
];
