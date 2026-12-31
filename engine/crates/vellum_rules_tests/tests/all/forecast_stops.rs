//! The upkeep stop of a player who can activate a forecast ability ([CR 702.57b]) under the smart
//! stops, which otherwise pass the upkeep.
//!
//! [CR 702.57b]: https://yawgatog.com/resources/magic-rules/#R70257b

use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, index_of};
use crate::facade::card::ObjectAbility;
use crate::facade::ids::Slot;
use crate::facade::state::{TurnStep, Zone};
use crate::facade::table::Capability;
use crate::facade::{CardTable, Choice, DecisionKind, Opt, Profile};

/// "Forecast — {2}, Reveal this card from your hand: Target player gains 1 life."
static FORECASTER: CardDef = card(
    "Test Forecaster",
    &[Face::EMPTY
        .cost(mana("{9}"))
        .types(Types::SORCERY)
        .abilities(&[Ability::forecast(
            mana("{2}"),
            &TargetSpec::player(),
            &gain_life(target_player(), 1),
        )])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &FORECASTER]);

/// A game in `g.me`'s upkeep with a forecast card in their hand and `lands` lands.
fn upkeep(lands: usize) -> (Game, Slot) {
    let deck = [(56, LAND.name), (4, FORECASTER.name)];
    let mut g = Game::with(&CARDS, &deck, Profile::SMART);
    let card = g.give(g.me, FORECASTER.name, Zone::Hand);
    for _ in 0..lands {
        g.give(g.me, LAND.name, Zone::Battlefield);
    }
    g.at(g.me, TurnStep::Upkeep);
    (g, card)
}

fn forecast(slot: Slot) -> Opt {
    Opt::Activate {
        slot,
        ability: ObjectAbility::own(0),
    }
}

#[test]
fn a_player_who_can_forecast_is_asked_in_their_upkeep_until_they_have() {
    let (mut g, card) = upkeep(4);
    assert!(g.t.can(Capability::Forecasts));
    let d = g.decide();
    assert_eq!((d.player, g.s.turn().step()), (g.me, TurnStep::Upkeep));
    g.pick(forecast(card));
    while g.decide().kind != DecisionKind::Priority || !g.s.stack().is_empty() {
        g.choose(Choice(0));
    }
    // It was activated this turn, so nothing is left to stop for, though the mana is there.
    assert_ne!(g.s.turn().step(), TurnStep::Upkeep);
}

#[test]
fn passing_the_upkeep_leaves_it() {
    let (mut g, card) = upkeep(2);
    assert!(index_of(&g.decide(), forecast(card)).is_some());
    g.choose(Choice(0));
    g.decide();
    assert_ne!(g.s.turn().step(), TurnStep::Upkeep);
}

#[test]
fn a_player_who_cannot_pay_for_the_forecast_is_not_asked() {
    let (mut g, _) = upkeep(1);
    g.decide();
    assert_ne!(g.s.turn().step(), TurnStep::Upkeep);
}

#[test]
fn an_opponents_upkeep_is_no_stop() {
    let (mut g, _) = upkeep(2);
    g.at(g.them, TurnStep::Upkeep);
    g.decide();
    assert_ne!(g.s.turn().step(), TurnStep::Upkeep);
}
