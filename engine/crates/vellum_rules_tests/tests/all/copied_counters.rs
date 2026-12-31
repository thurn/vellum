//! A permanent that enters as a copy with the counters of what it copies
//! ([`Replacement::enter_as_copy_with_its_counters`]): a permanent with more kinds of counters than
//! a card's scenario can set up, and kinds that the copy also enters with by itself.

use vellum_card::prelude::*;
use vellum_card::{Replacement, SubtypeWords};

use super::LAND;
use super::cast::{Game, cast};
use super::countdowns::settle;
use crate::facade::card::Purpose;
use crate::facade::{CardTable, Decklist, Opt, Profile, Slot};

static BEAR: CardDef = card(
    "Test Bear",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
static WALKER: CardDef = card(
    "Test Walker",
    &[Face {
        types: Types::PLANESWALKER,
        loyalty: Some(3),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
static SAGA: CardDef = card(
    "Test Saga",
    &[Face {
        types: Types::ENCHANTMENT,
        subtypes: SubtypeWords::new(Subtypes::of(&[Subtype::Saga])),
        abilities: &[
            Ability::chapters::<1, 5>().effect(&gain_life(you(), 1)),
            // The layers read keyword counters only in a game with a card that puts them.
            Ability::activated(Cost::NONE).effect(&add_counters(this(), CounterKind::Flying, 1)),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// "You may have this enter as a copy of any permanent on the battlefield. If you do, it enters with
/// the copied permanent's counters."
static COPIER: CardDef = card(
    "Test Copier",
    &[Face {
        types: Types::CREATURE,
        power: Some(3),
        toughness: Some(3),
        has_mana_cost: true,
        abilities: &[Ability::replacing(
            &Replacement::enter_as_copy_with_its_counters(&Filter::Any, None),
        )],
        ..Face::EMPTY
    }],
);
/// "If one or more counters would be put on a permanent, that many plus one of each of those kinds
/// are put on it instead."
static ONE_MORE: CardDef = card(
    "Test One More",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::replacing(&Replacement::counters_put(
            &Filter::Any,
            None,
            false,
            Rewrite::Plus(1),
        ))],
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &WALKER, &SAGA, &COPIER, &ONE_MORE]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (4, BEAR.name),
    (4, WALKER.name),
    (4, SAGA.name),
    (4, COPIER.name),
    (4, ONE_MORE.name),
];

/// More kinds than an entering permanent usually has.
const KINDS: &[(CounterKind, u8)] = &[
    (CounterKind::PlusOne, 2),
    (CounterKind::Shield, 1),
    (CounterKind::Stun, 3),
    (CounterKind::Charge, 1),
    (CounterKind::Oil, 4),
    (CounterKind::Time, 2),
    (CounterKind::Flying, 1),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn put(g: &mut Game, slot: Slot, counters: &[(CounterKind, u8)]) {
    for &(kind, n) in counters {
        let object = g.s.current(g.s.object_ref(slot)).unwrap();
        let _ = g.s.add_counters(object, kind, n, true).unwrap();
    }
}

/// Casts the copier and has it enter as a copy of `original`.
fn copy_of(g: &mut Game, original: Slot) -> Slot {
    let copier = g.give(g.me, COPIER.name, Zone::Hand);
    g.pick(cast(copier));
    g.pass_both();
    assert_eq!(g.current().prompt.purpose, Purpose::EnterAsCopy);
    g.pick(Opt::Object(original));
    copier
}

fn counters(g: &Game, slot: Slot, kind: CounterKind) -> u32 {
    g.s.counters_of(slot, kind).into()
}

#[test]
fn a_copy_enters_with_every_kind_of_counter() {
    let mut g = game();
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    put(&mut g, bear, KINDS);
    let copier = copy_of(&mut g, bear);
    settle(&mut g);
    for &(kind, n) in KINDS {
        assert_eq!(counters(&g, copier, kind), u32::from(n), "{kind:?}");
        assert_eq!(counters(&g, bear, kind), u32::from(n), "{kind:?}");
    }
    let copy = g.s.derived(copier);
    assert_eq!((copy.power, copy.toughness), (4, 4));
    assert!(copy.keywords.contains(Keywords::FLYING));
}

/// Each kind is one sum to an effect that changes how many counters are put, which so adds one to
/// each kind once.
#[test]
fn copied_counters_join_those_the_copy_enters_with_by_itself() {
    let mut g = game();
    g.give(g.me, ONE_MORE.name, Zone::Battlefield);
    let walker = g.give(g.me, WALKER.name, Zone::Battlefield);
    let loyalty = counters(&g, walker, CounterKind::Loyalty);
    put(&mut g, walker, KINDS);
    let copier = copy_of(&mut g, walker);
    assert_eq!(counters(&g, copier, CounterKind::Loyalty), 3 + loyalty + 1);
    for &(kind, n) in KINDS {
        assert_eq!(counters(&g, copier, kind), u32::from(n) + 1, "{kind:?}");
    }
}

#[test]
fn a_copy_of_a_saga_starts_with_its_own_lore_counter_too() {
    for more in [false, true] {
        let mut g = game();
        if more {
            g.give(g.me, ONE_MORE.name, Zone::Battlefield);
        }
        let saga = g.give(g.me, SAGA.name, Zone::Battlefield);
        let lore = counters(&g, saga, CounterKind::Lore);
        put(&mut g, saga, &[(CounterKind::Lore, 2 - lore as u8)]);
        let copier = copy_of(&mut g, saga);
        let expected = 3 + u32::from(more);
        assert_eq!(counters(&g, copier, CounterKind::Lore), expected);
        // One for each chapter reached.
        assert_eq!(g.s.triggers().len() + g.s.stack().len(), expected as usize);
    }
}
