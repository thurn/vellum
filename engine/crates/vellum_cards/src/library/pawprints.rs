//! Modes chosen within a budget of pawprints ([CR 700.2i]): "Some modal spells may instruct a
//! player to choose modes up to a specified number of pawprint symbols. While casting such a
//! spell, its controller can choose any number of modes such that the total number of pawprint
//! symbols listed for the chosen modes is not greater than the specified number."
//!
//! [CR 700.2i]: https://yawgatog.com/resources/magic-rules/#R7002i

use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{Action, P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, stack};

use crate::{names, props};

const LOSS: &str = names::SEASON_OF_LOSS;
const BURROW: &str = names::SEASON_OF_THE_BURROW;
const CREATURE: &str = props::GREEN_CREATURE.card;
const OTHER: &str = props::GREEN_WHITE_CREATURE.card;
const RABBIT: &str = "Rabbit Token";

/// The caster chooses the mode printed at `index`, counted from 0.
const fn mode(index: u8) -> Action {
    ME.answers(DecisionKind::Mode, Pick::Number { n: index as u64 })
}

/// The caster chooses no more modes.
const NO_MORE: Action = ME.answers(DecisionKind::Mode, Pick::Pass);

const fn loss(title: &'static str) -> Scenario {
    Scenario::new(title)
        .hand(P0, &[LOSS])
        .library(P0, &[names::ISLAND, names::ISLAND, names::ISLAND])
}

const fn burrow(title: &'static str) -> Scenario {
    Scenario::new(title)
        .hand(P0, &[BURROW])
        .library(P1, &[names::ISLAND, names::ISLAND, names::ISLAND])
}

const SWAMPS_AND_TWO: &[&str] = &[
    names::SWAMP,
    names::SWAMP,
    names::SWAMP,
    names::SWAMP,
    names::SWAMP,
    CREATURE,
    OTHER,
];

/// Season of Loss: "Each player sacrifices a creature of their choice" for one pawprint, "Draw a
/// card for each creature that died under your control this turn" for two, and "Each opponent
/// loses X life, where X is the number of creature cards in your graveyard" for three.
pub const LOSSES: &[Scenario] = &[
    loss("Season of Loss makes each player sacrifice five times")
        .battlefield(P0, &[names::SWAMP; 5])
        .battlefield(
            P1,
            &[CREATURE, CREATURE, CREATURE, CREATURE, CREATURE, OTHER],
        )
        .actions(&[
            ME.casts(LOSS),
            mode(0),
            mode(0),
            mode(0),
            mode(0),
            mode(0),
            stack(1),
            Resolve,
            THEM.picks(CREATURE),
            THEM.picks(CREATURE),
            THEM.picks(CREATURE),
            THEM.picks(CREATURE),
            THEM.picks(CREATURE),
            THEM.controls(OTHER, 1),
            THEM.controls(CREATURE, 0),
        ]),
    loss("Season of Loss sacrifices a creature and counts it twice for cards")
        .battlefield(P0, SWAMPS_AND_TWO)
        .actions(&[
            ME.casts(LOSS),
            mode(0),
            mode(1),
            mode(1),
            Resolve,
            ME.picks(CREATURE),
            ME.has_cards(Zone::Hand, 2),
            ME.controls(OTHER, 1),
        ]),
    loss("Season of Loss sacrifices two creatures and drains for both")
        .battlefield(P0, SWAMPS_AND_TWO)
        .battlefield(P1, &[CREATURE])
        .actions(&[
            ME.casts(LOSS),
            mode(0),
            mode(0),
            // Three pawprints are left, so each mode fits once more.
            ME.deciding(DecisionKind::Mode, 4),
            mode(2),
            Resolve,
            ME.picks(CREATURE),
            THEM.controls(CREATURE, 0),
            THEM.life(18),
            ME.life(20),
        ]),
    loss("Season of Loss is cast with no mode and does nothing")
        .battlefield(P0, SWAMPS_AND_TWO)
        .actions(&[
            ME.casts(LOSS),
            NO_MORE,
            Resolve,
            ME.controls(CREATURE, 1),
            ME.has_cards(Zone::Hand, 0),
            THEM.life(20),
        ]),
    loss("Season of Loss makes each of three players sacrifice")
        .seats(3)
        .battlefield(P0, SWAMPS_AND_TWO)
        .battlefield(P1, &[CREATURE, OTHER])
        .battlefield(P2, &[CREATURE, OTHER])
        .actions(&[
            ME.casts(LOSS),
            mode(0),
            NO_MORE,
            Resolve,
            ME.picks(CREATURE),
            THEM.picks(OTHER),
            Action::choose(P2, DecisionKind::ChooseObject, CREATURE),
            ME.controls(OTHER, 1),
            THEM.controls(CREATURE, 1),
        ]),
];

/// Season of the Burrow: a Rabbit for one pawprint, "Exile target nonland permanent. Its
/// controller draws a card" for two, and a permanent card returned from the graveyard for three.
pub const BURROWS: &[Scenario] = &[
    burrow("Season of the Burrow exiles two permanents and makes a Rabbit")
        .battlefield(P0, &[names::PLAINS; 5])
        .battlefield(P1, &[CREATURE, OTHER])
        .actions(&[
            ME.casts(BURROW),
            mode(0),
            mode(1),
            mode(1),
            ME.targets(CREATURE),
            ME.targets(OTHER),
            Resolve,
            ME.controls(RABBIT, 1),
            THEM.controls(CREATURE, 0),
            THEM.controls(OTHER, 0),
            THEM.has_cards(Zone::Exile, 2),
            THEM.has_cards(Zone::Hand, 2),
        ]),
    // See CR 700.2d and CR 608.2h: one permanent may be the target of both, and the second exile
    // still draws for the player who controlled it.
    burrow("Season of the Burrow exiles one permanent twice for two cards")
        .battlefield(P0, &[names::PLAINS; 5])
        .battlefield(P1, &[CREATURE, OTHER])
        .actions(&[
            ME.casts(BURROW),
            mode(1),
            // One pawprint is left after the second, and no later mode costs so little.
            mode(1),
            ME.targets(CREATURE),
            ME.targets(CREATURE),
            Resolve,
            THEM.has_cards(Zone::Exile, 1),
            THEM.has_cards(Zone::Hand, 2),
        ]),
    burrow("Season of the Burrow exiles a permanent and returns a card with a counter")
        .battlefield(P0, &[names::PLAINS; 5])
        .graveyard(P0, &[CREATURE])
        .battlefield(P1, &[OTHER])
        .actions(&[
            ME.casts(BURROW),
            mode(1),
            // Each target is the only one, so neither is asked for.
            mode(2),
            Resolve,
            THEM.controls(OTHER, 0),
            THEM.has_cards(Zone::Hand, 1),
            ME.controls(CREATURE, 1),
            ME.counters(CREATURE, CounterKind::Indestructible, 1),
        ]),
    burrow("Season of the Burrow offers no exile with only lands to target")
        .battlefield(P0, &[names::PLAINS; 5])
        .actions(&[
            ME.casts(BURROW),
            // The Rabbit, and no more modes.
            ME.deciding(DecisionKind::Mode, 2),
            mode(0),
            mode(0),
            NO_MORE,
            Resolve,
            ME.controls(RABBIT, 2),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as that
/// card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(LOSS, LOSSES), (BURROW, BURROWS)];
