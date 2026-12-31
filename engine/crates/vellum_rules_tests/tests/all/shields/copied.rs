//! The choice between two effects on damage that one card stands for, each of which has the damage
//! dealt to another player (CR 616.1): a shield and the one that a copy of its spell made, and two
//! redirections of spells with one name. The cards are test-only.
//!
//! Implements: none. Exercises CR 616.1 and CR 707.10.

use vellum_card::effect::build::{copy_spell, redirect_next_to_any_target, target};
use vellum_card::prelude::card;
use vellum_card::{Ability, CardDef, Purpose, TargetSpec, Types};

use super::super::LAND;
use super::super::cast::{Game, cast};
use super::{BEAR, FREE, PINGER, REWARD, ZAP};
use crate::facade::card::ObjectAbility;
use crate::facade::ids::Seat;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Decklist, Opt, Profile};

static ECHO: CardDef = card(
    "Test Echo",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&copy_spell(target()))])],
);
/// "The next 2 damage that a source of your choice would deal to you and/or permanents you control
/// this turn is dealt to any target instead."
static DETOUR: CardDef = card(
    "Test Detour",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&redirect_next_to_any_target(2))])],
);
static CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &REWARD, &ZAP, &ECHO, &DETOUR, &PINGER]);
const DECK: &Decklist = &[
    (22, LAND.name),
    (4, BEAR.name),
    (4, REWARD.name),
    (4, ZAP.name),
    (4, ECHO.name),
    (4, DETOUR.name),
    (4, PINGER.name),
];

/// Protects a creature with a shield of 2 that deals its damage to the opponent, and with one from
/// a copy of that spell that deals it to `copy_to`. Then the creature is dealt 2 damage.
fn protected_twice(copy_to: impl Fn(&Game) -> Seat) -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let bear = g.give(me, BEAR.name, Zone::Battlefield);
    let reward = g.give(me, REWARD.name, Zone::Hand);
    // The Bear is the only creature, so each spell that targets one asks for no target.
    g.pick(cast(reward));
    g.pick(Opt::Player(them));
    let echo = g.give(me, ECHO.name, Zone::Hand);
    g.pick(cast(echo));
    g.pass_both();
    // The copy's new second target.
    g.pick(Opt::Player(copy_to(&g)));
    g.pass_both();
    g.pass_both();
    let zap = g.give(me, ZAP.name, Zone::Hand);
    g.pick(cast(zap));
    g.pass_both();
    assert_eq!(g.s.object(bear).zone(), Zone::Battlefield);
    g
}

#[test]
fn a_copied_shield_is_told_from_the_original_by_the_player_it_deals_to() {
    for mine in [false, true] {
        let mut g = protected_twice(|g| g.me);
        let (me, them) = (g.me, g.them);
        let d = g.decide();
        assert_eq!(
            (d.prompt.purpose, d.player, d.len()),
            (Purpose::Replace, me, 2)
        );
        g.pick(Opt::Player(if mine { me } else { them }));
        g.decide();
        let lives = [me, them].map(|player| g.s.player(player).life());
        assert_eq!(lives, if mine { [18, 20] } else { [20, 18] });
    }
}

#[test]
fn a_copied_shield_that_deals_to_the_same_player_asks_nothing() {
    let mut g = protected_twice(|g| g.them);
    assert_ne!(g.decide().prompt.purpose, Purpose::Replace);
    assert_eq!(g.s.player(g.them).life(), 18);
}

#[test]
fn two_redirections_of_one_card_are_told_apart_by_the_player_dealt_the_damage() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    g.give(me, BEAR.name, Zone::Battlefield);
    let pinger = g.give(me, PINGER.name, Zone::Battlefield);
    for to in [me, them] {
        let detour = g.give(me, DETOUR.name, Zone::Hand);
        g.pick(cast(detour));
        g.pick(Opt::Player(to));
        g.pass_both();
        g.pick_object(pinger);
    }
    g.pick(Opt::Activate {
        slot: pinger,
        ability: ObjectAbility::own(0),
    });
    g.pick(Opt::Player(me));
    g.pass_both();
    let d = g.decide();
    let asked = (d.prompt.purpose, d.player, d.len());
    assert_eq!(asked, (Purpose::Replace, me, 2));
    g.pick(Opt::Player(them));
    g.decide();
    let lives = [me, them].map(|player| g.s.player(player).life());
    assert_eq!(lives, [20, 18]);
}
