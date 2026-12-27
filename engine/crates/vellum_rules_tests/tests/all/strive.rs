//! Strive's cost increase ([`SpellCost::PerExtraTarget`]), through a test spell shaped like
//! Consign to Dust's "Strive — This spell costs {2}{G} more to cast for each target beyond the
//! first. Destroy any number of target artifacts and/or enchantments." The increase is part of
//! the total cost (see CR 601.2f), so a spell cast without paying its mana cost still pays it;
//! it never changes the spell's mana value; a copy, which is not cast, pays nothing and keeps
//! its targets; and the number of targets offered is never one whose total cost can't be paid.
//!
//! Implements: none. Exercises one, three and no targets, a free cast, the mana value, a copy,
//! a spell whose targets are all gone, and the limit on the targets offered.

use vellum_card::effect::build::{destroy, target};
use vellum_card::phrases::instant_or_sorcery;
use vellum_card::{
    Ability, CardDef, Castings, Effect, Face, FaceIx, Filter, ManaCost, Players, RuleChange,
    SpellCost, TargetSpec, Types, Zone,
};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::decision::Choice;
use crate::facade::ids::Slot;
use crate::facade::{CardTable, Decision, DecisionKind, Decklist, Opt, Profile};

/// {1}{W} for each target beyond the first.
static PER_TARGET: ManaCost = ManaCost::new(1, [1, 0, 0, 0, 0, 0]);

/// A {W} instant: "Strive — This spell costs {1}{W} more to cast for each target beyond the
/// first. Destroy any number of target creatures."
static PURGE: CardDef = vellum_card::card(
    "Test Strive Purge",
    &[Face {
        cost: ManaCost::new(0, [1, 0, 0, 0, 0, 0]),
        types: Types::INSTANT,
        abilities: &[
            Ability::rule_change(&RuleChange::spell_costs(
                Players::You,
                Filter::Any,
                SpellCost::PerExtraTarget(&PER_TARGET),
            ))
            .on_the_stack()
            .strive(),
            Ability::spell()
                .target(&TargetSpec::creature().range(0, u8::MAX))
                .effect(&destroy(target())),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

#[test]
fn strive_must_work_only_on_the_stack() {
    use vellum_card::{Malformed, ZoneSet};
    static INCREASE: Ability = Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Any,
        SpellCost::PerExtraTarget(&PER_TARGET),
    ));
    static MIXED: Ability = INCREASE.in_zones(ZoneSet::STACK.union(ZoneSet::HAND));
    static INVALID: [Face; 2] = [
        Face::EMPTY.abilities(&[INCREASE]),
        Face::EMPTY.abilities(&[MIXED]),
    ];
    for face in &INVALID {
        let card = CardDef {
            name: "Test Invalid Strive",
            shape: vellum_card::definition::Shape::Single,
            faces: std::slice::from_ref(face),
            tokens: &[],
        };
        assert_eq!(card.check(), Err(Malformed::Strive));
    }
    assert_eq!(PURGE.check(), Ok(()));
}

/// "You may cast spells from your hand without paying their mana costs."
static OMNI: CardDef = vellum_card::card(
    "Test Strive Omni",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::rule_change(&RuleChange::cast_without_paying(
            Players::You,
            Filter::Any,
            Some(Zone::Hand),
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A {0} instant: "Copy target instant spell."
static TWIN: CardDef = vellum_card::card(
    "Test Strive Twin",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&Effect::CopySpell {
                spells: target(),
                count: vellum_card::Amount::Fixed(1),
                except: None,
                new_targets: false,
                controller: Players::You,
            })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static BEAR: CardDef = vellum_card::card(
    "Test Strive Bear",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static REDUCER: CardDef = vellum_card::card(
    "Test Strive Reducer",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(1),
        abilities: &[Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            instant_or_sorcery(),
            SpellCost::LessPerCreatureTarget(1),
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &PURGE, &OMNI, &TWIN, &BEAR, &REDUCER]);
const DECK: &Decklist = &[
    (24, LAND.name),
    (4, PURGE.name),
    (2, OMNI.name),
    (2, TWIN.name),
    (6, BEAR.name),
    (2, REDUCER.name),
];

struct Board {
    g: Game,
    purge: Slot,
    lands: Vec<Slot>,
    bears: Vec<Slot>,
}

/// The purge in hand, `lands` lands, and three bears on the other player's battlefield.
fn board(lands: usize) -> Board {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let purge = g.give(g.me, PURGE.name, Zone::Hand);
    let lands = (0..lands)
        .map(|_| g.give(g.me, LAND.name, Zone::Battlefield))
        .collect();
    let bears = (0..3)
        .map(|_| g.give(g.them, BEAR.name, Zone::Battlefield))
        .collect();
    Board {
        g,
        purge,
        lands,
        bears,
    }
}

fn numbers(d: &Decision) -> Vec<u8> {
    (0..d.len())
        .filter_map(|i| match d.candidates.option(Choice(i as u16)) {
            Some(Opt::Number(n)) => Some(n),
            _ => None,
        })
        .collect()
}

fn tapped(b: &Board) -> usize {
    b.lands
        .iter()
        .filter(|&&land| b.g.s.object(land).is_tapped())
        .count()
}

/// Casts the purge with `costs` at the first `n` bears.
fn cast_at(b: &mut Board, costs: Castings, n: u8) {
    b.g.pick(Opt::Cast {
        slot: b.purge,
        face: FaceIx::FRONT,
        costs,
    });
    assert_eq!(b.g.current().kind, DecisionKind::TargetCount);
    b.g.pick(Opt::Number(n));
    // The bears are interchangeable, so each target is answered once one is left to choose.
    while b.g.current().kind == DecisionKind::Target {
        b.g.choose(Choice(0));
    }
}

fn destroyed(b: &Board) -> usize {
    b.bears
        .iter()
        .filter(|&&bear| b.g.s.object(bear).zone() == Zone::Graveyard)
        .count()
}

#[test]
fn one_target_costs_the_mana_cost() {
    let mut b = board(5);
    cast_at(&mut b, Castings::NONE, 1);
    assert_eq!(tapped(&b), 1);
    b.g.pass_both();
    assert_eq!(destroyed(&b), 1);
}

/// Three targets cost {W} and twice {1}{W}: five mana.
#[test]
fn each_target_beyond_the_first_adds_the_increase() {
    let mut b = board(5);
    cast_at(&mut b, Castings::NONE, 3);
    assert_eq!(tapped(&b), 5);
    b.g.pass_both();
    assert_eq!(destroyed(&b), 3);
}

/// Zero targets is legal (any number), and costs the mana cost.
#[test]
fn no_targets_costs_the_mana_cost() {
    let mut b = board(5);
    cast_at(&mut b, Castings::NONE, 0);
    assert_eq!(tapped(&b), 1);
    b.g.pass_both();
    assert_eq!(destroyed(&b), 0);
    assert_eq!(b.g.s.object(b.purge).zone(), Zone::Graveyard);
}

/// A spell cast without paying its mana cost pays only the increases (see CR 601.2f).
#[test]
fn a_free_cast_pays_only_the_increases() {
    let mut b = board(4);
    b.g.give(b.g.me, OMNI.name, Zone::Battlefield);
    cast_at(&mut b, Castings::FREE, 3);
    assert_eq!(tapped(&b), 4, "two increases of {{1}}{{W}}");
    b.g.pass_both();
    assert_eq!(destroyed(&b), 3);
}

/// The increase is no part of the mana cost, so the spell's mana value stays 1 (see CR 202.3).
#[test]
fn the_mana_value_on_the_stack_is_unchanged() {
    let mut b = board(5);
    cast_at(&mut b, Castings::NONE, 3);
    assert_eq!(b.g.s.mana_value(&b.g.t, b.purge), 1);
}

/// With mana for two targets only, three are not offered: the cast never begins unpaid.
#[test]
fn a_number_of_targets_that_cannot_be_paid_is_not_offered() {
    let mut b = board(3);
    b.g.pick(Opt::Cast {
        slot: b.purge,
        face: FaceIx::FRONT,
        costs: Castings::NONE,
    });
    let d = b.g.current();
    assert_eq!(d.kind, DecisionKind::TargetCount);
    assert_eq!(numbers(&d), [0, 1, 2]);
}

/// A copy keeps its targets and is not cast, so it pays nothing. It destroys both bears, and
/// the original, whose targets are then all gone, doesn't resolve (see CR 608.2b).
#[test]
fn a_copy_keeps_its_targets_and_the_original_then_does_not_resolve() {
    let mut b = board(3);
    cast_at(&mut b, Castings::NONE, 2);
    assert_eq!(tapped(&b), 3);
    let twin = b.g.give(b.g.me, TWIN.name, Zone::Hand);
    b.g.pick(cast(twin));
    b.g.pass_both();
    assert_eq!(b.g.s.stack().len(), 2, "the copy above the original");
    b.g.pass_both();
    assert_eq!(destroyed(&b), 2);
    b.g.pass_both();
    assert!(b.g.s.stack().is_empty());
    assert_eq!(b.g.s.object(b.purge).zone(), Zone::Graveyard);
    assert_eq!(destroyed(&b), 2);
}

/// With a creature-target reducer and a nearly empty mana pool (only 1 or 2 lands), strive's
/// generic increases are reduced while colored pips remain required.
#[test]
fn strive_with_creature_target_reducer_and_nearly_empty_pool() {
    // 1 land: 0 or 1 targets cost {W}; 2 targets cost {W}{W} (not payable).
    let mut b = board(1);
    b.g.give(b.g.me, REDUCER.name, Zone::Battlefield);
    b.g.pick(Opt::Cast {
        slot: b.purge,
        face: FaceIx::FRONT,
        costs: Castings::NONE,
    });
    let d = b.g.current();
    assert_eq!(d.kind, DecisionKind::TargetCount);
    assert_eq!(numbers(&d), [0, 1]);

    // 2 lands: 2 targets cost {W} + {1}{W} - {2} = {W}{W} (payable), 3 targets cost {W}{W}{W}.
    let mut b = board(2);
    b.g.give(b.g.me, REDUCER.name, Zone::Battlefield);
    b.g.pick(Opt::Cast {
        slot: b.purge,
        face: FaceIx::FRONT,
        costs: Castings::NONE,
    });
    let d = b.g.current();
    assert_eq!(d.kind, DecisionKind::TargetCount);
    assert_eq!(numbers(&d), [0, 1, 2]);
    b.g.pick(Opt::Number(2));
    while b.g.current().kind == DecisionKind::Target {
        b.g.choose(Choice::at(0));
    }
    assert_eq!(tapped(&b), 2);
}
