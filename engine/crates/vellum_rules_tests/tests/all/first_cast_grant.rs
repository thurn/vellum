//! "The first spell you cast each turn has cascade" ([`vellum_card::nth_cast_by_its_caster`] in an
//! effect on spells), with test-only cards. Each player's spells are counted apart, whether or not
//! the permanent was on the battlefield as they were cast, and each instance of cascade triggers
//! separately (see CR 702.85c).

use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::game;
use crate::facade::ids::{Seat, Slot};
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile};

const fn spell(cost: u8, types: Types) -> Face {
    Face::EMPTY.cost(ManaCost::generic(cost)).types(types)
}

static NEXUS: CardDef = card(
    "Test Nexus",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .cost(ManaCost::generic(2))
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(Filter::All(&[
                nth_cast_by_its_caster(1),
                yours(),
                Filter::InZone(Zone::Stack),
            ])),
            condition: None,
            modifications: &[Modification::grant_to_cards(0)],
        })])
        .grants(&[Ability::cascade()])],
);
static SPELL: CardDef = card("Test Spell", &[spell(2, Types::INSTANT)]);
static HIT: CardDef = card("Test Hit", &[spell(1, Types::INSTANT)]);
static CASCADER: CardDef = card(
    "Test Cascader",
    &[spell(2, Types::INSTANT).abilities(&[Ability::cascade()])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &NEXUS, &SPELL, &HIT, &CASCADER]);
const DECK: &Decklist = &[
    (20, LAND.name),
    (2, NEXUS.name),
    (4, SPELL.name),
    (4, HIT.name),
    (1, CASCADER.name),
];

fn mana(g: &mut Game, player: Seat) {
    let added = g.s.add_mana(player, None, ManaColor::White, 6).unwrap();
    g.x.events.push(added);
}

/// A game in which each player has mana, and the starting player controls `nexuses` of them.
fn game(nexuses: usize) -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for _ in 0..nexuses {
        g.give(g.me, NEXUS.name, Zone::Battlefield);
    }
    for player in [g.me, g.them] {
        mana(&mut g, player);
    }
    g
}

/// Has the player with priority, `player`, cast a card named `name`, and returns it with how many
/// abilities triggered.
fn cast_one(g: &mut Game, player: Seat, name: &str) -> (Slot, usize) {
    let slot = g.give(player, name, Zone::Hand);
    let before = g.s.stack().len();
    g.pick(cast(slot));
    // Its caster orders two abilities that trigger at once.
    while g.current().kind != DecisionKind::Priority {
        g.choose(crate::facade::Choice(0));
    }
    (slot, g.s.stack().len() - before - 1)
}

fn cast_by_me(g: &mut Game, name: &str) -> (Slot, usize) {
    cast_one(g, g.me, name)
}

/// Resolves everything on the stack, casting nothing that is offered.
fn resolve_all(g: &mut Game) {
    while !g.s.stack().is_empty() {
        if g.current().kind == DecisionKind::CastOffer {
            g.pick(Opt::Pass);
        } else {
            g.pass_both();
        }
    }
}

#[test]
fn the_first_spell_cascades_and_the_spell_it_casts_is_the_second() {
    let mut g = game(1);
    let hit = g.on_top(g.me, HIT.name);
    let (_, triggers) = cast_by_me(&mut g, SPELL.name);
    assert_eq!(triggers, 1);
    g.pass_both();
    assert_eq!(g.current().kind, DecisionKind::CastOffer);
    g.pick(cast(hit));
    // The two spells, and no other ability.
    assert_eq!(g.s.stack().len(), 2);
    resolve_all(&mut g);
    assert_eq!(cast_by_me(&mut g, SPELL.name).1, 0);
}

#[test]
fn a_spell_cast_before_the_permanent_arrived_counts() {
    let mut g = game(0);
    assert_eq!(cast_by_me(&mut g, SPELL.name).1, 0);
    g.give(g.me, NEXUS.name, Zone::Battlefield);
    // The first spell is still on the stack, and was cast without the ability.
    assert_eq!(cast_by_me(&mut g, SPELL.name).1, 0);
    // The permanent itself, cast as a spell, is the first of its turn.
    let mut g = game(0);
    assert_eq!(cast_by_me(&mut g, NEXUS.name).1, 0);
    resolve_all(&mut g);
    assert_eq!(cast_by_me(&mut g, SPELL.name).1, 0);
}

#[test]
fn each_instance_of_cascade_triggers() {
    // Its own cascade, and the one given to it.
    let mut g = game(1);
    assert_eq!(cast_by_me(&mut g, CASCADER.name).1, 2);
    // One given by each of two permanents.
    let mut g = game(2);
    assert_eq!(cast_by_me(&mut g, SPELL.name).1, 2);
}

#[test]
fn each_players_spells_are_counted_apart() {
    let mut g = game(1);
    let (me, them) = (g.me, g.them);
    // An opponent's first spell has nothing, and does not take the place of yours.
    g.choose(crate::facade::Choice(0));
    assert_eq!(cast_one(&mut g, them, SPELL.name).1, 0);
    resolve_all(&mut g);
    assert_eq!(cast_one(&mut g, me, SPELL.name).1, 1);
}

#[test]
fn the_first_spell_of_the_next_turn_an_opponents_has_it() {
    let mut g = game(1);
    assert_eq!(cast_by_me(&mut g, SPELL.name).1, 1);
    resolve_all(&mut g);
    g.s.begin_turn(&g.t).unwrap();
    g.main(g.them);
    for player in [g.me, g.them] {
        mana(&mut g, player);
    }
    g.s.board().set_priority(g.me);
    assert_eq!(cast_by_me(&mut g, SPELL.name).1, 1);
}

#[test]
fn countering_the_spell_leaves_its_cascade() {
    let mut g = game(1);
    let hit = g.on_top(g.me, HIT.name);
    let (slot, _) = cast_by_me(&mut g, SPELL.name);
    let spell = g.s.spell(g.s.object_ref(slot)).unwrap();
    let mut game = game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    assert!(
        crate::facade::actions::counter::counter(&mut game, spell, Zone::Graveyard, None).unwrap()
    );
    g.pass_both();
    assert_eq!(g.current().kind, DecisionKind::CastOffer);
    g.pick(cast(hit));
    assert_eq!(g.s.object(slot).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(hit).zone(), Zone::Stack);
}
