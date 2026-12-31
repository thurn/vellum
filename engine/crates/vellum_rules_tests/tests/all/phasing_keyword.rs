//! The keyword phasing in the untap step ([CR 502.1]): "First, all phased-in permanents with
//! phasing that the active player controls phase out, and all phased-out permanents that the
//! active player controlled when they phased out phase in. This all happens simultaneously."
//! Shown with test cards that have the keyword, and one that gives it.
//!
//! [CR 502.1]: https://yawgatog.com/resources/magic-rules/#R5021

use vellum_card::definition::card;
use vellum_card::effect::build::{creature as creature_filter, phase_swap};
use vellum_card::{
    Ability, CardDef, Effect, Face, Filter, Keywords, LayerSpec, ManaCost, Modification, Objects,
    Types,
};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::bitboard::Bitboard;
use crate::facade::continuous::layers;
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::Sink;
use crate::facade::state::{TurnStep, Zone};
use crate::facade::table::Capability;
use crate::facade::turn;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Profile};

const fn creature(keywords: Keywords) -> Face {
    Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        keywords,
        has_mana_cost: true,
        ..Face::EMPTY
    }
}

static BEAR: CardDef = card("Test Bear", &[creature(Keywords::NONE)]);
static PHASER: CardDef = card("Test Phaser", &[creature(Keywords::PHASING)]);
/// An artifact with phasing, which a test attaches to a creature.
static WORN: CardDef = card(
    "Test Shroud",
    &[Face {
        types: Types::ARTIFACT,
        keywords: Keywords::PHASING,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// "Creatures have phasing."
static GIVER: CardDef = card(
    "Test Tide",
    &[Face {
        types: Types::ENCHANTMENT,
        has_mana_cost: true,
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::Types(Types::CREATURE),
            },
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::PHASING)],
        })],
        ..Face::EMPTY
    }],
);

/// "Simultaneously, all phased-out creatures phase in and all creatures with phasing phase out."
static SWAP: CardDef = card(
    "Test Swap",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&Effect::Keyword(&phase_swap(&creature_filter())))])],
);

static KEYWORD: CardTable = CardTable::new(&[&LAND, &BEAR, &PHASER, &WORN, &SWAP]);
static GIVEN: CardTable = CardTable::new(&[&LAND, &BEAR, &GIVER]);
static NEITHER: CardTable = CardTable::new(&[&LAND, &BEAR]);

fn game() -> Game {
    Game::with(
        &KEYWORD,
        &[
            (32, LAND.name),
            (4, BEAR.name),
            (4, SWAP.name),
            (2, PHASER.name),
            (2, WORN.name),
        ],
        Profile::EXACT,
    )
}

fn given() -> Game {
    Game::with(
        &GIVEN,
        &[(32, LAND.name), (6, BEAR.name), (2, GIVER.name)],
        Profile::EXACT,
    )
}

fn settle(g: &mut Game) {
    layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    if let Err(violation) = g.s.check_invariants(&g.t) {
        panic!("{violation:?}");
    }
}

/// Ends the turn of the player who isn't `active` and begins the turn of `active`, through its
/// untap step.
fn untap_step_of(g: &mut Game, active: Seat) {
    let before = if active == g.me { g.them } else { g.me };
    g.at(before, TurnStep::End);
    settle(g);
    turn::end_step(&mut g.s, &g.t, &mut g.x.events).unwrap();
    turn::begin_turn(&mut g.s, &g.t, &mut g.x.events).unwrap();
    assert_eq!(g.s.turn().active(), active);
    settle(g);
}

fn attach(g: &mut Game, worn: Slot, host: Slot) {
    g.s.board().attach(worn, host);
    settle(g);
}

/// "First, all phased-in permanents with phasing that the active player controls phase out": the
/// other player's untap step moves nothing of theirs, and a creature without the keyword stays.
#[test]
fn it_phases_out_and_in_during_its_controllers_untap_steps() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let phaser = g.give(me, PHASER.name, Zone::Battlefield);
    let bear = g.give(me, BEAR.name, Zone::Battlefield);
    settle(&mut g);
    g.s.board().set_tapped(phaser, true);

    untap_step_of(&mut g, them);
    assert!(g.s.phased_out().is_empty());
    untap_step_of(&mut g, me);
    assert_eq!(g.s.phased_out(), Bitboard::single(phaser));
    // It phased out before anything untapped, so it is still tapped.
    assert!(g.s.object(phaser).is_tapped());
    assert!(g.s.permanent_at(bear).is_some());
    untap_step_of(&mut g, them);
    assert_eq!(g.s.phased_out(), Bitboard::single(phaser));
    untap_step_of(&mut g, me);
    assert!(g.s.phased_out().is_empty());
    assert!(!g.s.object(phaser).is_tapped());
    assert!(!g.s.object(phaser).is_summoning_sick());
}

/// "This all happens simultaneously": one that phases in as another phases out stays in, and the
/// one that phases out doesn't come back in the same step.
#[test]
fn one_phases_out_as_another_phases_in() {
    let mut g = game();
    let me = g.me;
    let first = g.give(me, PHASER.name, Zone::Battlefield);
    settle(&mut g);
    untap_step_of(&mut g, me);
    let second = g.give(me, PHASER.name, Zone::Battlefield);
    settle(&mut g);
    for out in [second, first, second] {
        untap_step_of(&mut g, me);
        assert_eq!(g.s.phased_out(), Bitboard::single(out));
    }
}

/// See [CR 702.26h]: "If an object would simultaneously phase out directly and indirectly, it just
/// phases out indirectly." On a permanent that stays, it phases out alone, and phases in attached
/// to that permanent again (see [CR 702.26i]).
///
/// [CR 702.26h]: https://yawgatog.com/resources/magic-rules/#R70226h
/// [CR 702.26i]: https://yawgatog.com/resources/magic-rules/#R70226i
#[test]
fn an_attachment_with_phasing_goes_with_its_host_or_alone() {
    for host in [PHASER.name, BEAR.name] {
        let mut g = game();
        let me = g.me;
        let host = g.give(me, host, Zone::Battlefield);
        let worn = g.give(me, WORN.name, Zone::Battlefield);
        attach(&mut g, worn, host);
        let stays = !g.s.derived(host).keywords.contains(Keywords::PHASING);
        untap_step_of(&mut g, me);
        assert!(g.s.phased_out().contains(worn));
        assert_eq!(g.s.permanent_at(host).is_some(), stays);
        untap_step_of(&mut g, me);
        assert!(g.s.phased_out().is_empty());
        assert_eq!(g.s.object(worn).attached_to(), Some(host));
    }
}

/// An artifact that phased out directly phases in during its controller's untap step, though what
/// it was attached to phased out after it and another player's untap step phases that in: only
/// one "that phased out indirectly won't phase in by itself" (see [CR 702.26g]).
///
/// [CR 702.26g]: https://yawgatog.com/resources/magic-rules/#R70226g
#[test]
fn an_attachment_that_phased_out_first_does_not_wait_for_its_host() {
    // Whose untap step comes first after the host has phased out.
    for host_first in [false, true] {
        let mut g = game();
        let (me, them) = (g.me, g.them);
        let host = g.give(them, BEAR.name, Zone::Battlefield);
        let worn = g.give(me, WORN.name, Zone::Battlefield);
        attach(&mut g, worn, host);
        untap_step_of(&mut g, me);
        assert_eq!(g.s.phased_out(), Bitboard::single(worn));
        g.s.phase_out(&g.t, g.s.permanents_in(Bitboard::single(host)))
            .unwrap();
        settle(&mut g);
        if host_first {
            untap_step_of(&mut g, them);
            assert_eq!(g.s.phased_out(), Bitboard::single(worn));
            untap_step_of(&mut g, me);
            assert_eq!(g.s.object(worn).attached_to(), Some(host));
        } else {
            untap_step_of(&mut g, me);
            assert_eq!(g.s.phased_out(), Bitboard::single(host));
            assert_eq!(g.s.object(worn).attached_to(), None);
        }
        assert!(g.s.permanent_at(worn).is_some());
    }
}

/// A creature that was given phasing phases out as one that prints it does, and phases in though
/// it lost the ability meanwhile: the untap step phases in "all phased-out permanents that the
/// active player controlled when they phased out". It then stays.
#[test]
fn a_creature_given_phasing_comes_back_without_it() {
    let mut g = given();
    let me = g.me;
    let bear = g.give(me, BEAR.name, Zone::Battlefield);
    let giver = g.give(me, GIVER.name, Zone::Battlefield);
    settle(&mut g);
    untap_step_of(&mut g, me);
    assert_eq!(g.s.phased_out(), Bitboard::single(bear));
    g.s.move_object(&mut Sink::off(), giver, Zone::Graveyard, Place::Top)
        .unwrap();
    settle(&mut g);
    for _ in 0..2 {
        untap_step_of(&mut g, me);
        assert!(g.s.phased_out().is_empty());
    }
}

/// Only a game in which something has or gives the keyword looks for it.
#[test]
fn a_game_without_the_keyword_does_not_look_for_it() {
    assert!(game().t.can(Capability::Phasing));
    assert!(given().t.can(Capability::Phasing));
    let plain = Game::with(&NEITHER, &[(36, LAND.name), (4, BEAR.name)], Profile::EXACT);
    assert!(!plain.t.can(Capability::Phasing));
}

/// The player casts Test Swap and it resolves.
fn swap(g: &mut Game) {
    let spell = g.give(g.me, SWAP.name, Zone::Hand);
    settle(g);
    g.pick(cast(spell));
    g.pass_both();
    settle(g);
}

fn send_out(g: &mut Game, slot: Slot) {
    g.s.phase_out(&g.t, g.s.permanents_in(Bitboard::single(slot)))
        .unwrap();
    settle(g);
}

/// Creatures of every player change places. A noncreature stays out, and one with phasing stays in.
#[test]
fn a_swap_changes_both_groups_at_once() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let mine = g.give(me, PHASER.name, Zone::Battlefield);
    let theirs = g.give(them, PHASER.name, Zone::Battlefield);
    let bear = g.give(them, BEAR.name, Zone::Battlefield);
    let phased = g.give(me, PHASER.name, Zone::Battlefield);
    let land = g.give(me, LAND.name, Zone::Battlefield);
    let worn = g.give(me, WORN.name, Zone::Battlefield);
    settle(&mut g);
    for slot in [bear, phased, land] {
        send_out(&mut g, slot);
    }
    swap(&mut g);
    // The one with phasing that came back didn't phase out again.
    let out: Bitboard<_> = [mine, theirs, land].into_iter().collect();
    assert_eq!(g.s.phased_out(), out);
    assert!(g.s.permanent_at(worn).is_some());
    swap(&mut g);
    let out: Bitboard<_> = [phased, land].into_iter().collect();
    assert_eq!(g.s.phased_out(), out);
}

/// What phased out indirectly goes with its host each way, and stays out while its host does
/// (see [CR 702.26g]): "An Aura, Equipment, or Fortification that phased out indirectly won't phase in
/// by itself, but instead phases in along with the permanent it's attached to."
///
/// [CR 702.26g]: https://yawgatog.com/resources/magic-rules/#R70226g
#[test]
fn a_swap_takes_attachments_with_their_hosts() {
    let mut g = game();
    let me = g.me;
    let host = g.give(me, PHASER.name, Zone::Battlefield);
    let worn = g.give(me, WORN.name, Zone::Battlefield);
    attach(&mut g, worn, host);
    swap(&mut g);
    assert!(g.s.phased_out().contains(host) && g.s.phased_out().contains(worn));
    swap(&mut g);
    assert!(g.s.phased_out().is_empty());
    assert_eq!(g.s.object(worn).attached_to(), Some(host));

    // A creature attached to a land that phased out waits for the land.
    let land = g.give(me, LAND.name, Zone::Battlefield);
    let bear = g.give(me, BEAR.name, Zone::Battlefield);
    attach(&mut g, bear, land);
    send_out(&mut g, land);
    assert!(g.s.phased_out().contains(bear));
    swap(&mut g);
    assert!(g.s.phased_out().contains(land) && g.s.phased_out().contains(bear));
}

/// With nothing to phase, the spell does nothing.
#[test]
fn a_swap_of_nothing_changes_nothing() {
    let mut g = game();
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    swap(&mut g);
    assert!(g.s.phased_out().is_empty());
    assert!(g.s.permanent_at(bear).is_some());
}
