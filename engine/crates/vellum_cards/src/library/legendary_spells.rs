//! The casting restriction of a legendary instant or sorcery ([CR 205.4e]): "A player can’t cast a
//! legendary instant or sorcery spell unless that player controls a legendary creature or a
//! legendary planeswalker."
//!
//! [CR 205.4e]: https://yawgatog.com/resources/magic-rules/#R2054e

use vellum_engine::Zone;
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{Action, Assertion, ME, Resolve, THEM, stack};

use crate::{names, props};

const STRIKE: &str = names::ISILDURS_FATEFUL_STRIKE;
const LEGEND: &str = names::ISAMARU_HOUND_OF_KONDA;
/// A legendary planeswalker.
const WALKER: &str = props::PLANESWALKER.card;
/// A legendary artifact that is no creature.
const APPLE: &str = names::APPLE_OF_EDEN_ISU_RELIC;
const BEARS: &str = props::GREEN_CREATURE.card;
const SWAMP: &str = names::SWAMP;
const PLAINS: &str = names::PLAINS;
const MOUNTAIN: &str = names::MOUNTAIN;
const BOLT: &str = names::LIGHTNING_BOLT;

/// Whether player 0 can cast the Strike from their hand.
const fn can_cast(available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: P0,
        zone: Zone::Hand,
        card: STRIKE,
        available,
    })
}

const RESTRICTED: &[Scenario] = &[
    Scenario::new("A legendary instant can't be cast without a legendary creature")
        .interaction(&[APPLE, LEGEND])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, APPLE, BEARS])
        // An opponent's legendary creature is not one its caster controls.
        .battlefield(P1, &[LEGEND])
        .hand(P0, &[STRIKE])
        .actions(&[can_cast(false)]),
    Scenario::new("A legendary creature lets its controller cast a legendary instant")
        .interaction(&[LEGEND])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, LEGEND])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[STRIKE])
        .actions(&[
            ME.casts(STRIKE),
            ME.targets(BEARS),
            Resolve,
            THEM.controls(BEARS, 0),
        ]),
    Scenario::new("A legendary planeswalker lets its controller cast a legendary instant")
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, WALKER])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[STRIKE])
        .actions(&[ME.casts(STRIKE), Resolve, THEM.controls(BEARS, 0)]),
    Scenario::new("Losing the legendary creature doesn't stop a legendary instant already cast")
        .interaction(&[LEGEND, BOLT])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, LEGEND])
        .battlefield(P1, &[BEARS, MOUNTAIN])
        .hand(P0, &[STRIKE])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.casts(STRIKE),
            ME.targets(BEARS),
            THEM.casts(BOLT),
            // Nobody can respond, so the Bolt resolves at once.
            THEM.targets(LEGEND),
            stack(1),
            ME.controls(LEGEND, 0),
            Resolve,
            THEM.controls(BEARS, 0),
        ]),
];

/// "If its controller has more than four cards in hand, they exile cards from their hand equal to
/// the difference."
const DOWN_TO_FOUR: &[Scenario] = &[
    Scenario::new("The destroyed creature's controller exiles down to four cards")
        .interaction(&[LEGEND])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, LEGEND])
        .battlefield(P1, &[BEARS])
        // The land it could play keeps player 0 deciding, so nobody draws before the count.
        .hand(P0, &[STRIKE, PLAINS])
        .hand(P1, &[PLAINS, PLAINS, PLAINS, PLAINS, MOUNTAIN, SWAMP])
        .actions(&[
            ME.casts(STRIKE),
            ME.targets(BEARS),
            Resolve,
            THEM.picks(MOUNTAIN),
            THEM.picks(SWAMP),
            THEM.controls(BEARS, 0),
            THEM.has(Zone::Exile, MOUNTAIN, 1),
            THEM.has(Zone::Exile, SWAMP, 1),
            THEM.has_cards(Zone::Hand, 4),
        ]),
    Scenario::new("A controller with four cards in hand exiles none")
        .interaction(&[LEGEND])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, LEGEND])
        .battlefield(P1, &[BEARS])
        // The land it could play keeps player 0 deciding, so nobody draws before the count.
        .hand(P0, &[STRIKE, PLAINS])
        .hand(P1, &[PLAINS, PLAINS, PLAINS, PLAINS])
        .actions(&[
            ME.casts(STRIKE),
            ME.targets(BEARS),
            Resolve,
            THEM.controls(BEARS, 0),
            THEM.has_cards(Zone::Hand, 4),
            THEM.has_cards(Zone::Exile, 0),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(STRIKE, RESTRICTED), (STRIKE, DOWN_TO_FOUR)];
