//! Numbers computed from X: two raised to the power X ([CR 107.3a]), X counters moved by a "when
//! you do" ability that a payment of {X} triggers ([CR 122.5], [CR 603.12]), and counters a
//! permanent enters with that X makes fewer ([CR 107.1b], [CR 107.3m]).
//!
//! [CR 107.1b]: https://yawgatog.com/resources/magic-rules/#R1071b
//! [CR 107.3a]: https://yawgatog.com/resources/magic-rules/#R1073a
//! [CR 107.3m]: https://yawgatog.com/resources/magic-rules/#R1073m
//! [CR 122.5]: https://yawgatog.com/resources/magic-rules/#R1225
//! [CR 603.12]: https://yawgatog.com/resources/magic-rules/#R60312

use vellum_engine::state::CounterKind;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{Action, ME, Permanent, Resolve, THEM, advance_to, wins};

use crate::{names, props};

const MATHEMAGICS: &str = names::MATHEMAGICS;
const TESTER: &str = names::TESTER_OF_THE_TANGENTIAL;
const TRUDGE: &str = names::SLUMBERING_TRUDGE;
const INSIGHT: &str = names::TEFERIS_AGELESS_INSIGHT;
const MANIAC: &str = names::LABORATORY_MANIAC;
const SEASON: &str = names::DOUBLING_SEASON;
const REANIMATE: &str = names::REANIMATE;
const BOLT: &str = names::LIGHTNING_BOLT;
const UNSUMMON: &str = names::UNSUMMON;
const BEARS: &str = props::GREEN_CREATURE.card;
const ISLAND: &str = names::ISLAND;
const FOREST: &str = names::FOREST;
const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;

/// "Target player draws 2ˣ cards": one card for an X of 0 and eight for an X of 3, which twice X
/// would make none and six. The cards are drawn one at a time (see CR 121.2), so a replacement of
/// a draw applies to each, and a player told to draw 128 draws from an empty library.
const POWERS_OF_TWO: &[Scenario] = &[
    Scenario::new("Mathemagics with an X of 0 draws one card")
        .battlefield(P0, &[ISLAND; 2])
        .hand(P0, &[MATHEMAGICS])
        .library(P0, &[ISLAND; 4])
        .actions(&[
            ME.casts(MATHEMAGICS),
            ME.targets_player(ME),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("Mathemagics with an X of 3 has the target player draw eight cards")
        .battlefield(P0, &[ISLAND; 8])
        .hand(P0, &[MATHEMAGICS])
        .library(P1, &[ISLAND; 12])
        .actions(&[
            ME.casts(MATHEMAGICS),
            ME.x(3),
            ME.targets_player(THEM),
            Resolve,
            ME.has_cards(Zone::Hand, 0),
            THEM.has_cards(Zone::Hand, 8),
            THEM.has_cards(Zone::Library, 4),
        ]),
    Scenario::new("Teferi's Ageless Insight replaces each of the four draws of Mathemagics")
        .interaction(&[INSIGHT])
        .permanents(P0, &[Permanent::new(INSIGHT)])
        .battlefield(P0, &[ISLAND; 6])
        .hand(P0, &[MATHEMAGICS])
        .library(P0, &[ISLAND; 12])
        .actions(&[
            ME.casts(MATHEMAGICS),
            ME.x(2),
            ME.targets_player(ME),
            Resolve,
            ME.has_cards(Zone::Hand, 8),
        ]),
    Scenario::new("Mathemagics with an X of 7 draws from an empty library")
        .battlefield(P0, &[ISLAND; 16])
        .hand(P0, &[MATHEMAGICS])
        .library(P1, &[ISLAND; 5])
        .actions(&[
            ME.casts(MATHEMAGICS),
            ME.x(7),
            ME.targets_player(THEM),
            Resolve,
            wins(ME),
        ]),
    Scenario::new("Laboratory Maniac replaces the draw of 128 that finds the library empty")
        .interaction(&[MANIAC])
        .permanents(P0, &[Permanent::new(MANIAC)])
        .battlefield(P0, &[ISLAND; 16])
        .hand(P0, &[MATHEMAGICS])
        .library(P0, &[ISLAND; 5])
        .actions(&[
            ME.casts(MATHEMAGICS),
            ME.x(7),
            ME.targets_player(ME),
            Resolve,
            wins(ME),
        ]),
    Scenario::new(
        "Teferi's Ageless Insight with Mathemagics and a huge X stops once the library is empty",
    )
    .interaction(&[INSIGHT])
    .permanents(P0, &[Permanent::new(INSIGHT)])
    .battlefield(P0, &[ISLAND; 42])
    .hand(P0, &[MATHEMAGICS])
    .library(P0, &[ISLAND; 5])
    .actions(&[
        ME.casts(MATHEMAGICS),
        ME.x(20),
        ME.targets_player(ME),
        Resolve,
        wins(THEM),
    ]),
];

const GROWN: &[Permanent] = &[Permanent::new(TESTER).counters(CounterKind::PlusOne, 3)];
const TO_COMBAT: Action = advance_to(1, TurnStep::BeginningOfCombat);

const fn plus_one(card: &'static str, count: u8) -> Action {
    ME.counters(card, CounterKind::PlusOne, count)
}

/// "You may pay {X}. When you do, move X +1/+1 counters from this creature onto another target
/// creature." The target is chosen as the second ability goes on the stack, after the payment. As
/// many counters move as there are (see CR 609.3), and none where either creature is gone.
const MOVES_X_COUNTERS: &[Scenario] = &[
    Scenario::new("Tester of the Tangential moves the X counters it paid for")
        .permanents(P0, GROWN)
        .battlefield(P0, &[BEARS, ISLAND, ISLAND])
        .actions(&[
            TO_COMBAT,
            Resolve,
            ME.yes(),
            ME.x(2),
            Resolve,
            plus_one(TESTER, 1),
            plus_one(BEARS, 2),
        ]),
    Scenario::new("Tester of the Tangential has only three counters to move for an X of 4")
        .permanents(P0, GROWN)
        .battlefield(P0, &[BEARS, ISLAND, ISLAND, ISLAND, ISLAND])
        .actions(&[
            TO_COMBAT,
            Resolve,
            ME.yes(),
            ME.x(4),
            Resolve,
            plus_one(TESTER, 0),
            plus_one(BEARS, 3),
        ]),
    Scenario::new("Paying an X of 0 for Tester of the Tangential moves no counters")
        .permanents(P0, GROWN)
        .battlefield(P0, &[BEARS, ISLAND])
        .actions(&[
            TO_COMBAT,
            Resolve,
            ME.yes(),
            ME.x(0),
            Resolve,
            plus_one(TESTER, 3),
            plus_one(BEARS, 0),
        ]),
    Scenario::new("The counters stay where their recipient was removed in response")
        .interaction(&[BOLT])
        .permanents(P0, GROWN)
        .battlefield(P0, &[BEARS, ISLAND, ISLAND])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            TO_COMBAT,
            Resolve,
            ME.yes(),
            ME.x(2),
            THEM.casts(BOLT),
            THEM.targets(BEARS),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            // With nothing left to do, both players pass and the move resolves too.
            plus_one(TESTER, 3),
        ]),
    Scenario::new("No counters arrive where Tester of the Tangential left in response")
        .interaction(&[UNSUMMON])
        .permanents(P0, GROWN)
        .battlefield(P0, &[BEARS, ISLAND, ISLAND])
        .battlefield(P1, &[ISLAND])
        .hand(P1, &[UNSUMMON])
        .actions(&[
            TO_COMBAT,
            Resolve,
            ME.yes(),
            ME.x(2),
            THEM.casts(UNSUMMON),
            THEM.targets(TESTER),
            Resolve,
            plus_one(BEARS, 0),
        ]),
    Scenario::new("Doubling Season doubles the counters that Tester of the Tangential moves")
        .interaction(&[SEASON])
        .permanents(P0, GROWN)
        .battlefield(P0, &[SEASON, BEARS, ISLAND, ISLAND])
        .actions(&[
            TO_COMBAT,
            Resolve,
            ME.yes(),
            ME.x(2),
            Resolve,
            plus_one(TESTER, 1),
            plus_one(BEARS, 4),
        ]),
    Scenario::new("Increment compares the mana spent with the counters it has already put")
        .battlefield(P0, &[TESTER, FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[BEARS, BEARS])
        .actions(&[
            // Two mana is more than its 1 power, then no more than either of its 2 and 2.
            ME.casts(BEARS),
            Resolve,
            plus_one(TESTER, 1),
            Resolve,
            ME.casts(BEARS),
            Resolve,
            ME.controls(BEARS, 2),
            plus_one(TESTER, 1),
        ]),
];

const fn stunned(count: u8) -> Action {
    ME.counters(TRUDGE, CounterKind::Stun, count)
}

/// "This creature enters with a number of stun counters on it equal to three minus X. If X is 2 or
/// less, it enters tapped." An X above 3 leaves no counters (see CR 107.1b), and X is 0 for a
/// creature that was not cast.
const FEWER_FOR_X: &[Scenario] = &[
    Scenario::new("Slumbering Trudge with an X of 0 enters tapped with three stun counters")
        .battlefield(P0, &[FOREST])
        .hand(P0, &[TRUDGE])
        .actions(&[ME.casts(TRUDGE), Resolve, stunned(3), ME.tapped(TRUDGE, 1)]),
    Scenario::new("Slumbering Trudge with an X of 2 enters tapped with one stun counter")
        .battlefield(P0, &[FOREST; 3])
        .hand(P0, &[TRUDGE])
        .actions(&[
            ME.casts(TRUDGE),
            ME.x(2),
            Resolve,
            stunned(1),
            ME.tapped(TRUDGE, 1),
        ]),
    Scenario::new("Slumbering Trudge with an X of 3 enters untapped with no stun counters")
        .battlefield(P0, &[FOREST; 4])
        .hand(P0, &[TRUDGE])
        .actions(&[
            ME.casts(TRUDGE),
            ME.x(3),
            Resolve,
            stunned(0),
            ME.tapped(TRUDGE, 0),
        ]),
    Scenario::new("Slumbering Trudge with an X of 4 enters untapped with no stun counters")
        .battlefield(P0, &[FOREST; 5])
        .hand(P0, &[TRUDGE])
        .actions(&[
            ME.casts(TRUDGE),
            ME.x(4),
            Resolve,
            stunned(0),
            ME.tapped(TRUDGE, 0),
        ]),
    Scenario::new("Slumbering Trudge that was not cast enters as with an X of 0")
        .interaction(&[REANIMATE])
        .battlefield(P0, &[SWAMP])
        .graveyard(P0, &[TRUDGE])
        .hand(P0, &[REANIMATE])
        .actions(&[
            ME.casts(REANIMATE),
            Resolve,
            stunned(3),
            ME.tapped(TRUDGE, 1),
        ]),
    Scenario::new("Doubling Season doubles the stun counters of Slumbering Trudge, still tapped")
        .interaction(&[SEASON])
        .battlefield(P0, &[SEASON, FOREST, FOREST])
        .hand(P0, &[TRUDGE])
        .actions(&[
            ME.casts(TRUDGE),
            ME.x(1),
            Resolve,
            stunned(4),
            ME.tapped(TRUDGE, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (MATHEMAGICS, POWERS_OF_TWO),
    (TESTER, MOVES_X_COUNTERS),
    (TRUDGE, FEWER_FOR_X),
];
