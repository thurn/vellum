//! "The next instant or sorcery spell you cast this turn has storm", with test-only cards: which
//! cast it waits for, what ends it, and what the ability counts.

use vellum_card::definition::card;
use vellum_card::effect::build::{copy_spell, counter, gain_life, target};
use vellum_card::prelude::{
    Cost, Effect, Governed, KeywordEffect, NextSpellEffect, Players, RuleChange, When,
};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::card::{
    Ability, CardDef, Face, ManaCost, ObjectAbility, TargetKind, TargetSpec, Types,
};
use crate::facade::filter::Filter;
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::{TurnStep, Zone};
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

const NOTHING: Face = Face::EMPTY.cost(ManaCost::NONE);
const SPELLS: Filter = Filter::Types(Types::INSTANT.union(Types::SORCERY));

const fn mark(when: When) -> RuleChange {
    RuleChange {
        players: Players::You,
        what: Governed::CastSpells(SPELLS),
        when,
    }
}
static MARK: RuleChange = mark(When::AsUsual);
static FLASH: RuleChange = mark(When::AsInstant);
static YOURS: KeywordEffect =
    KeywordEffect::NextSpell(NextSpellEffect::NextSpellHasStorm(Players::You, &MARK));
static EACH: KeywordEffect = KeywordEffect::NextSpell(NextSpellEffect::NextSpellHasStorm(
    Players::EachPlayer,
    &MARK,
));

/// "{0}: The next instant or sorcery spell you cast this turn has storm."
static MASTER: CardDef = card(
    "Test Master",
    &[NOTHING
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::NONE).effect(&Effect::Keyword(&YOURS))])],
);
/// The same for each player.
static SHARED: CardDef = card(
    "Test Shared Master",
    &[NOTHING
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::NONE).effect(&Effect::Keyword(&EACH))])],
);
/// "{0}: Copy target spell."
static COPIER: CardDef = card(
    "Test Copier",
    &[NOTHING
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::NONE)
            .targeting(&[TargetSpec::one(TargetKind::Spell, Filter::Any)])
            .effect(&copy_spell(target()))])],
);
/// "You gain 1 life."
static PLAIN: CardDef = card(
    "Test Plain",
    &[NOTHING
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&gain_life(Players::You, 1))])],
);
/// "You gain 1 life. Storm"
static PRINTED: CardDef = card(
    "Test Printed Storm",
    &[NOTHING.types(Types::SORCERY).abilities(&[
        Ability::spell().effect(&gain_life(Players::You, 1)),
        Ability::storm(),
    ])],
);
static CREATURE: CardDef = card(
    "Test Creature",
    &[Face {
        power: Some(1),
        toughness: Some(1),
        ..NOTHING.types(Types::CREATURE)
    }],
);
/// "Counter target spell."
static COUNTER: CardDef = card(
    "Test Counter",
    &[NOTHING.types(Types::INSTANT).abilities(&[Ability::spell()
        .targeting(&[TargetSpec::one(TargetKind::Spell, Filter::Any)])
        .effect(&counter(target()))])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &MASTER, &SHARED, &COPIER, &PLAIN, &PRINTED, &CREATURE, &COUNTER,
]);
const DECK: &Decklist = &[
    (20, "Test Land"),
    (1, "Test Master"),
    (1, "Test Shared Master"),
    (1, "Test Copier"),
    (5, "Test Plain"),
    (1, "Test Printed Storm"),
    (3, "Test Creature"),
    (1, "Test Counter"),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Activates the ability of `artifact` and leaves it on the stack.
fn activate(g: &mut Game, artifact: Slot) {
    g.pick(Opt::Activate {
        slot: artifact,
        ability: ObjectAbility::own(0),
    });
}

/// A game whose starting player has `permanent`, activated `times` times and resolved.
fn promised(permanent: &str, times: usize) -> (Game, Slot) {
    let mut g = game();
    let master = g.give(g.me, permanent, Zone::Battlefield);
    for _ in 0..times {
        activate(&mut g, master);
        g.pass_both();
    }
    (g, master)
}

fn put(g: &mut Game, name: &str) -> Slot {
    let card = g.give(g.me, name, Zone::Hand);
    g.pick(cast(card));
    card
}

/// Resolves everything on the stack.
fn settle(g: &mut Game) {
    while !g.s.stack().is_empty() {
        g.pass_both();
    }
}

/// Casts `name` from its owner's hand, resolves everything and says how much life they gained.
fn gained(g: &mut Game, name: &str) -> i32 {
    let before = life(g, g.me);
    put(g, name);
    settle(g);
    life(g, g.me) - before
}

fn life(g: &Game, player: Seat) -> i32 {
    g.s.player(player).life().into()
}

/// The marks and the abilities that triggered are the only trace: a spell of another kind counts
/// as a spell cast before and leaves the mark, which one spell of its kind uses up.
#[test]
fn a_creature_spell_is_counted_and_leaves_storm_to_the_next_instant() {
    let (mut g, _) = promised(MASTER.name, 1);
    assert_eq!(gained(&mut g, CREATURE.name), 0);
    assert_eq!(gained(&mut g, CREATURE.name), 0);
    assert_eq!(gained(&mut g, PLAIN.name), 3);
    assert_eq!(gained(&mut g, PLAIN.name), 1, "only the next one has storm");
}

/// CR 702.40a: a copy is made "for each other spell that was cast before it", so none for the first.
#[test]
fn the_first_spell_of_the_turn_uses_it_up_for_nothing() {
    let (mut g, _) = promised(MASTER.name, 1);
    assert_eq!(gained(&mut g, PLAIN.name), 1);
    assert_eq!(gained(&mut g, PLAIN.name), 1);
}

/// CR 702.40b: "If a spell has multiple instances of storm, each triggers separately."
#[test]
fn every_grant_goes_to_the_same_spell_beside_a_printed_storm() {
    for (name, instances) in [(PLAIN.name, 2), (PRINTED.name, 3)] {
        let (mut g, _) = promised(MASTER.name, 2);
        assert_eq!(gained(&mut g, CREATURE.name), 0);
        let before = life(&g, g.me);
        put(&mut g, name);
        while g.current().kind != DecisionKind::Priority {
            g.choose(Choice(0));
        }
        settle(&mut g);
        assert_eq!(life(&g, g.me) - before, 1 + instances, "{name}");
        assert_eq!(gained(&mut g, PLAIN.name), 1);
    }
}

/// CR 707.10: "a copy of a spell isn't cast", so it neither uses the mark up nor is counted.
#[test]
fn a_copy_put_on_the_stack_leaves_it_and_is_not_counted() {
    let mut g = game();
    let master = g.give(g.me, MASTER.name, Zone::Battlefield);
    let copier = g.give(g.me, COPIER.name, Zone::Battlefield);
    let before = life(&g, g.me);
    let first = put(&mut g, PLAIN.name);
    activate(&mut g, master);
    g.pass_both();
    activate(&mut g, copier);
    if g.current().kind != DecisionKind::Priority {
        g.pick_object(first);
    }
    settle(&mut g);
    assert_eq!(life(&g, g.me) - before, 2);
    assert_eq!(gained(&mut g, PLAIN.name), 2);
}

/// The ability is the spell's, whatever becomes of what gave it.
#[test]
fn it_survives_the_permanent_that_granted_it() {
    let (mut g, master) = promised(MASTER.name, 1);
    g.s.move_object(
        &mut crate::facade::replacement::event::Sink::off(),
        master,
        Zone::Exile,
        crate::facade::zone::Place::Top,
    )
    .unwrap();
    gained(&mut g, CREATURE.name);
    assert_eq!(gained(&mut g, PLAIN.name), 2);
}

/// The copies are made from the spell's last known information (see CR 608.2h), and the answer is
/// not a spell cast before it.
#[test]
fn a_countered_spell_is_still_copied() {
    let (mut g, _) = promised(MASTER.name, 1);
    gained(&mut g, CREATURE.name);
    let before = life(&g, g.me);
    let spell = put(&mut g, PLAIN.name);
    let answer = g.give(g.them, COUNTER.name, Zone::Hand);
    g.s.board().set_priority(g.them);
    g.pick(cast(answer));
    if g.current().kind != DecisionKind::Priority {
        g.pick_object(spell);
    }
    g.pass_both();
    assert_eq!(g.s.object(spell).zone(), Zone::Graveyard);
    settle(&mut g);
    assert_eq!(life(&g, g.me) - before, 1);
}

/// Another player's spell is counted and is not "you cast", and a grant to each player waits for
/// the spell of each, whose copies are that player's.
#[test]
fn each_caster_has_their_own_next_spell() {
    for (name, theirs) in [(MASTER.name, 1), (SHARED.name, 2)] {
        let (mut g, _) = promised(name, 1);
        gained(&mut g, CREATURE.name);
        let before = life(&g, g.them);
        let card = g.give(g.them, PLAIN.name, Zone::Hand);
        g.s.board().set_priority(g.them);
        g.pick(cast(card));
        settle(&mut g);
        assert_eq!(life(&g, g.them) - before, theirs, "{name}");
        assert_eq!(gained(&mut g, PLAIN.name), 3, "{name}");
    }
}

#[test]
fn it_ends_with_the_turn() {
    let (mut g, _) = promised(MASTER.name, 1);
    let marked = |g: &Game| !g.s.started_rules_for(g.me).is_empty();
    assert!(marked(&g));
    let me: Seat = g.me;
    g.at(me, TurnStep::End);
    for _ in 0..20 {
        if !marked(&g) {
            break;
        }
        g.choose(Choice(0));
    }
    assert!(!marked(&g));
}

/// The definition check refuses a rule change that would permit something of its own.
#[test]
fn the_check_refuses_a_mark_that_permits_something() {
    let spells = vellum_card::effect::storm_spells;
    assert!(spells(&MARK).is_some());
    assert!(spells(&FLASH).is_none());
}
