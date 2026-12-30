//! "A player who controls more permanents than each other player can't play lands or cast artifact
//! spells. That player may sacrifice a permanent of their choice for that player to ignore this
//! effect until end of turn." ([`Players::ControllingMostPermanents`],
//! [`Ability::sacrifice_to_ignore`]), with test-only cards: what is counted, who may take the special
//! action, and which effect it is about (see CR 116.2d).

use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, index_of};
use crate::facade::PlayerSet;
use crate::facade::bitboard::Bitboard;
use crate::facade::card::ObjectAbility;
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::{TurnStep, Zone};
use crate::facade::{CardTable, Decklist, Opt, Profile, land_plays_left};

const fn leader_cant(what: Governed) -> RuleChange {
    RuleChange {
        players: Players::ControllingMostPermanents,
        what,
        when: When::Never,
    }
}

static DAMPER: CardDef = card(
    "Test Damper",
    &[Face::EMPTY.types(Types::ENCHANTMENT).abilities(&[
        Ability::rule_change(&leader_cant(Governed::PlayLands)),
        Ability::rule_change(&leader_cant(Governed::CastSpells(Filter::Types(
            Types::ARTIFACT,
        )))),
        Ability::sacrifice_to_ignore(Cost::of_parts(&[CostPart::sacrifice(Filter::Any)])),
    ])],
);
static RELIC: CardDef = card(
    "Test Relic",
    &[Face {
        has_mana_cost: true,
        ..Face::EMPTY.cost(ManaCost::NONE)
    }
    .types(Types::ARTIFACT)],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &DAMPER, &RELIC]);
const DECK: &Decklist = &[(20, LAND.name), (3, DAMPER.name), (6, RELIC.name)];

/// The sacrifice for the effect of the permanent in `slot`.
fn ignores(slot: Slot) -> Opt {
    Opt::Activate {
        slot,
        ability: ObjectAbility::own(2),
    }
}

fn offers(g: &mut Game, option: Opt) -> bool {
    index_of(&g.current(), option).is_some()
}

/// My main phase. I control `dampers` of them and `lands` lands, and the opponent one relic.
fn game(dampers: usize, lands: usize) -> (Game, Vec<Slot>, Vec<Slot>) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let dampers = (0..dampers)
        .map(|_| g.give(me, DAMPER.name, Zone::Battlefield))
        .collect();
    let lands = (0..lands)
        .map(|_| g.give(me, LAND.name, Zone::Battlefield))
        .collect();
    g.give(g.them, RELIC.name, Zone::Battlefield);
    g.main(me);
    (g, dampers, lands)
}

fn stopped(g: &mut Game, player: Seat, relic: Slot) -> bool {
    let cast = g.offers_cast(relic);
    let land = land_plays_left(&g.s, &g.t, player) > 0;
    assert_eq!(cast, land, "both bans apply or neither");
    !cast
}

#[test]
fn each_one_needs_a_sacrifice_of_its_own() {
    let (mut g, dampers, lands) = game(2, 4);
    let me = g.me;
    let relic = g.give(me, RELIC.name, Zone::Hand);
    assert!(stopped(&mut g, me, relic));
    for (i, (&damper, &land)) in dampers.iter().zip(&lands).enumerate() {
        g.pick(ignores(damper));
        g.pick_object(land);
        assert!(g.s.stack().is_empty());
        assert!(!offers(&mut g, ignores(damper)));
        assert_eq!(stopped(&mut g, me, relic), i == 0);
    }
}

#[test]
fn only_the_player_with_the_most_may_sacrifice_whoever_controls_it() {
    let (mut g, dampers, _) = game(1, 1);
    let (me, them) = (g.me, g.them);
    assert!(offers(&mut g, ignores(dampers[0])));
    g.s.board().set_priority(them);
    assert!(!offers(&mut g, ignores(dampers[0])));
    // Two each: nobody has the most.
    g.give(them, RELIC.name, Zone::Battlefield);
    assert!(!offers(&mut g, ignores(dampers[0])));
    // On my turn the opponent has the most.
    let given = g.give(them, LAND.name, Zone::Battlefield);
    assert!(offers(&mut g, ignores(dampers[0])));
    g.pick(ignores(dampers[0]));
    g.pick_object(given);
    assert_eq!(g.s.object(given).zone(), Zone::Graveyard);
    g.s.board().set_priority(me);
    assert!(!offers(&mut g, ignores(dampers[0])));
}

#[test]
fn a_phased_out_permanent_does_not_count() {
    let (mut g, _, lands) = game(1, 1);
    let me = g.me;
    let relic = g.give(me, RELIC.name, Zone::Hand);
    assert!(stopped(&mut g, me, relic));
    g.s.phase_out(&g.t, g.s.permanents_in(Bitboard::single(lands[0])))
        .unwrap();
    assert!(!stopped(&mut g, me, relic));
}

/// They ignore it until the turn ends, however many permanents they control.
#[test]
fn the_player_still_ignores_it_when_they_lead_again() {
    let (mut g, dampers, lands) = game(1, 1);
    let me = g.me;
    let relic = g.give(me, RELIC.name, Zone::Hand);
    g.pick(ignores(dampers[0]));
    g.pick_object(lands[0]);
    for _ in 0..3 {
        g.give(me, LAND.name, Zone::Battlefield);
    }
    assert!(!stopped(&mut g, me, relic));
    assert!(!offers(&mut g, ignores(dampers[0])));
}

/// Under the smart stops the sacrifice alone asks for nothing, but the player is asked in their main
/// phase while they hold a card that the effect may stop.
#[test]
fn the_sacrifice_alone_stops_the_game_only_where_it_could_free_a_card() {
    let everyone = PlayerSet::only(Seat::P0).union(PlayerSet::only(Seat::P1));
    let profile = Profile {
        quiet_pointless: everyone,
        ..Profile::SMART
    };
    for holds in [false, true] {
        let mut g = Game::with(&CARDS, DECK, profile);
        let me = g.me;
        for _ in 0..2 {
            g.give(me, DAMPER.name, Zone::Battlefield);
        }
        if holds {
            g.give(me, RELIC.name, Zone::Hand);
        }
        g.main(me);
        let turn = g.s.turn().number();
        g.decide();
        let asked = g.s.turn().number() == turn && g.s.turn().step() == TurnStep::PrecombatMain;
        assert_eq!(asked, holds);
    }
}
