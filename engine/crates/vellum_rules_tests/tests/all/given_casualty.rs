//! Casualty that a permanent gives the instant and sorcery spells its controller casts
//! ([CR 702.153a], [CR 702.153b]): which casts it adds, what they sacrifice, and when a copy is made.
//!
//! [CR 702.153a]: https://yawgatog.com/resources/magic-rules/#R702153a
//! [CR 702.153b]: https://yawgatog.com/resources/magic-rules/#R702153b

use vellum_card::prelude::*;
use vellum_card::{CardDef, ManaCost, SpecIx};

use super::LAND;
use super::cast::{Game, index_of, object_index};
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

const FREE: Face = Face::EMPTY.cost(ManaCost::NONE);

const GIVES_ONE: &[Ability] = &[Ability::rule_change(&RuleChange::spells_have_casualty(
    instant_or_sorcery(),
    1,
))];
const GIVES_TWO: &[Ability] = &[Ability::rule_change(&RuleChange::spells_have_casualty(
    instant_or_sorcery(),
    2,
))];

/// "Each instant and sorcery spell you cast has casualty 1."
static GIVER: CardDef = card(
    "Test Casualty Giver",
    &[FREE.types(Types::ENCHANTMENT).abilities(GIVES_ONE)],
);
/// "Each instant and sorcery spell you cast has casualty 2."
static GREATER: CardDef = card(
    "Test Casualty Greater",
    &[FREE.types(Types::ENCHANTMENT).abilities(GIVES_TWO)],
);
/// A 4/4 that gives casualty 1.
static LEADER: CardDef = card(
    "Test Casualty Leader",
    &[FREE
        .types(Types::CREATURE)
        .power_toughness(4, 4)
        .abilities(GIVES_ONE)],
);
/// "Each instant and sorcery spell you cast has conspire."
static CONSPIRER: CardDef = card(
    "Test Casualty Conspirer",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange::spells_have_conspire(
            instant_or_sorcery(),
        ))])],
);

const fn body(power: i8) -> Face {
    Face {
        colors: Colors::RED,
        ..FREE.types(Types::CREATURE).power_toughness(power, 9)
    }
}
static ZERO: CardDef = card("Test Casualty Zero", &[body(0)]);
static ONE: CardDef = card("Test Casualty One", &[body(1)]);
static TWO: CardDef = card("Test Casualty Two", &[body(2)]);

/// "Target player loses 1 life."
const BOLT_FACE: Face = Face {
    colors: Colors::RED,
    ..FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&lose_life(Players::Target(SpecIx::new(0)), 1))])
};
static BOLT: CardDef = card("Test Casualty Bolt", &[BOLT_FACE]);
/// "Casualty 1", printed.
static PRINTED: CardDef = card(
    "Test Casualty Printed",
    &[BOLT_FACE.casting(&[CastingOption::Casualty(1)])],
);
/// "Flashback {0}"
static LOOTING: CardDef = card(
    "Test Casualty Flashback",
    &[BOLT_FACE.casting(&[CastingOption::Flashback {
        cost: ManaCost::NONE,
        parts: &[],
    }])],
);
/// "Whenever you cast an instant or sorcery spell, you gain 1 life."
static WATCHER: CardDef = card(
    "Test Casualty Watcher",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))
                .effect(&gain_life(you(), 1)),
        ])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &GIVER, &LEADER, &ZERO, &ONE, &TWO, &BOLT, &PRINTED, &LOOTING, &WATCHER,
]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (5, GIVER.name),
    (1, LEADER.name),
    (2, ZERO.name),
    (8, ONE.name),
    (4, TWO.name),
    (1, BOLT.name),
    (1, PRINTED.name),
    (1, LOOTING.name),
    (1, WATCHER.name),
];

/// Games in which two keywords are given, which share the options that a cast has room for.
static WITH_GREATER: CardTable = CardTable::new(&[&LAND, &GIVER, &GREATER, &ONE, &TWO, &BOLT]);
static WITH_CONSPIRE: CardTable = CardTable::new(&[&LAND, &GIVER, &CONSPIRER, &ONE, &TWO, &BOLT]);
const fn deck_with(other: &'static CardDef) -> [(u8, &'static str); 6] {
    [
        (30, LAND.name),
        (2, GIVER.name),
        (2, other.name),
        (8, ONE.name),
        (4, TWO.name),
        (1, BOLT.name),
    ]
}

/// A game in which I control `mine`.
fn game(mine: &[&CardDef]) -> Game {
    game_of(&CARDS, DECK, mine)
}

fn game_of(cards: &'static CardTable, deck: &'static Decklist, mine: &[&CardDef]) -> Game {
    let mut g = Game::with(cards, deck, Profile::EXACT);
    for def in mine {
        g.give(g.me, def.name, Zone::Battlefield);
    }
    g
}

const GREATER_DECK: &Decklist = &deck_with(&GREATER);
const CONSPIRE_DECK: &Decklist = &deck_with(&CONSPIRER);

fn greater(mine: &[&CardDef]) -> Game {
    game_of(&WITH_GREATER, GREATER_DECK, mine)
}

fn count(g: &Game, name: &str) -> usize {
    (g.s.battlefield().iter())
        .filter(|&&slot| g.s.definition_name(&g.t, slot) == name)
        .count()
}

/// The options that each way to cast `slot` offered now pays for, in order.
fn ways(g: &mut Game, slot: Slot) -> Vec<Castings> {
    let d = g.current();
    let mut found: Vec<_> = (0..d.len())
        .filter_map(|i| match d.candidates.option(Choice::at(i)) {
            Some(Opt::Cast {
                slot: of, costs, ..
            }) if of == slot => Some(costs),
            _ => None,
        })
        .collect();
    found.sort_by_key(|costs| costs.bits());
    found
}

/// Casts `slot` for `costs` at the opponent, sacrificing or tapping `paid` where it is offered,
/// until a player has priority. Returns the number of objects on the stack.
fn begin(g: &mut Game, slot: Slot, costs: Castings, paid: &[Slot]) -> usize {
    g.pick(Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs,
    });
    loop {
        let d = g.current();
        if d.kind == DecisionKind::Priority {
            return g.s.stack().len();
        }
        let them = index_of(&d, Opt::Player(g.them));
        let object = paid.iter().find_map(|&slot| object_index(&d, slot));
        g.choose(them.or(object).unwrap_or(Choice(0)));
    }
}

fn finish(g: &mut Game) {
    while !g.s.stack().is_empty() {
        let d = g.current();
        let pass = index_of(&d, Opt::Pass);
        g.choose(pass.unwrap_or(Choice(0)));
    }
}

fn lost(g: &Game) -> i16 {
    20 - g.s.player(g.them).life()
}

const PAID: Castings = Castings::only(0);
const BOTH: Castings = Castings::only(0).with(1);

#[test]
fn a_creature_with_the_power_is_sacrificed_and_the_spell_is_copied() {
    for (creature, offered) in [
        (&ZERO, vec![Castings::NONE]),
        (&ONE, vec![Castings::NONE, PAID]),
        (&TWO, vec![Castings::NONE, PAID]),
    ] {
        let mut g = game(&[&GIVER, creature]);
        let spell = g.give(g.me, BOLT.name, Zone::Hand);
        assert_eq!(ways(&mut g, spell), offered, "{}", creature.name);
    }
    let mut g = game(&[&GIVER, &WATCHER, &ONE]);
    let spell = g.give(g.me, BOLT.name, Zone::Hand);
    assert_eq!(begin(&mut g, spell, PAID, &[]), 3, "with the watcher's");
    assert_eq!(count(&g, ONE.name), 0);
    finish(&mut g);
    assert_eq!(lost(&g), 2);
    assert_eq!(g.s.player(g.me).life(), 21, "the copy is not cast");
}

#[test]
fn a_spell_cast_without_the_payment_resolves_once() {
    let mut g = game(&[&GIVER, &ONE]);
    let spell = g.give(g.me, BOLT.name, Zone::Hand);
    assert_eq!(begin(&mut g, spell, Castings::NONE, &[]), 1);
    finish(&mut g);
    assert_eq!((lost(&g), count(&g, ONE.name)), (1, 1));
}

#[test]
fn an_opponents_spell_is_given_none() {
    let mut g = game(&[&GIVER]);
    g.give(g.them, ONE.name, Zone::Battlefield);
    let spell = g.give(g.them, BOLT.name, Zone::Hand);
    g.main(g.them);
    assert_eq!(ways(&mut g, spell), [Castings::NONE]);
}

/// See CR 702.153b. Each instance takes a creature of its own.
#[test]
fn two_givers_are_paid_for_separately() {
    let mut g = game(&[&GIVER, &GIVER, &ONE]);
    let spell = g.give(g.me, BOLT.name, Zone::Hand);
    assert_eq!(ways(&mut g, spell), [Castings::NONE, PAID]);

    for (costs, copies) in [(PAID, 1), (BOTH, 2)] {
        let mut g = game(&[&GIVER, &GIVER, &ONE, &ONE, &ONE]);
        let spell = g.give(g.me, BOLT.name, Zone::Hand);
        assert_eq!(ways(&mut g, spell), [Castings::NONE, PAID, BOTH]);
        assert_eq!(begin(&mut g, spell, costs, &[]), 1 + copies);
        assert_eq!(count(&g, ONE.name), 3 - copies);
        finish(&mut g);
        assert_eq!(usize::try_from(lost(&g)), Ok(1 + copies));
    }
}

#[test]
fn a_printed_casualty_is_paid_for_before_a_given_one() {
    for (costs, copies) in [(Castings::NONE, 0), (PAID, 1), (BOTH, 2)] {
        let mut g = game(&[&GIVER, &ONE, &ONE]);
        let spell = g.give(g.me, PRINTED.name, Zone::Hand);
        assert_eq!(ways(&mut g, spell), [Castings::NONE, PAID, BOTH]);
        assert_eq!(begin(&mut g, spell, costs, &[]), 1 + copies);
        assert_eq!(count(&g, ONE.name), 2 - copies);
    }
}

/// Casualty 1 and casualty 2 cost differently, so a cast says which of them it pays for.
#[test]
fn casualties_of_two_numbers_are_told_apart() {
    let (one, two) = (PAID, Castings::only(1));
    let mut g = greater(&[&GIVER, &GREATER, &ONE]);
    let spell = g.give(g.me, BOLT.name, Zone::Hand);
    assert_eq!(ways(&mut g, spell), [Castings::NONE, one]);

    let mut g = greater(&[&GIVER, &GREATER, &ONE, &TWO]);
    let spell = g.give(g.me, BOLT.name, Zone::Hand);
    assert_eq!(ways(&mut g, spell), [Castings::NONE, one, two, BOTH]);
    assert_eq!(begin(&mut g, spell, two, &[]), 2);
    assert_eq!((count(&g, ONE.name), count(&g, TWO.name)), (1, 0));
}

/// A game may give both keywords, and a spell cast for one is not copied for the other.
#[test]
fn casualty_and_conspire_are_given_to_the_same_spell() {
    let (conspire, casualty) = (PAID, Castings::only(1));
    for (costs, tapped, left, stack) in [(conspire, 2, 3, 2), (casualty, 0, 2, 2), (BOTH, 2, 2, 3)]
    {
        let mut g = game_of(
            &WITH_CONSPIRE,
            CONSPIRE_DECK,
            &[&GIVER, &CONSPIRER, &ONE, &ONE, &ONE],
        );
        let spell = g.give(g.me, BOLT.name, Zone::Hand);
        assert_eq!(
            ways(&mut g, spell),
            [Castings::NONE, conspire, casualty, BOTH]
        );
        // The creatures to tap and to sacrifice are the player's choice: tap two, and sacrifice
        // the third.
        let creatures: Vec<Slot> = (g.s.battlefield().iter().copied())
            .filter(|&slot| g.s.definition_name(&g.t, slot) == ONE.name)
            .collect();
        g.pick(Opt::Cast {
            slot: spell,
            face: FaceIx::FRONT,
            costs,
        });
        while g.current().kind != DecisionKind::Priority {
            let d = g.current();
            let them = index_of(&d, Opt::Player(g.them));
            let untapped = (creatures.iter())
                .filter(|&&slot| !g.s.object(slot).is_tapped())
                .find_map(|&slot| object_index(&d, slot));
            g.choose(them.or(untapped).unwrap_or(Choice(0)));
        }
        assert_eq!(count(&g, ONE.name), left);
        let now_tapped = (creatures.iter())
            .filter(|&&slot| g.s.object(slot).zone() == Zone::Battlefield)
            .filter(|&&slot| g.s.object(slot).is_tapped())
            .count();
        assert_eq!(now_tapped, tapped);
        assert_eq!(g.s.stack().len(), stack);
    }
}

/// The spell has casualty only while the permanent that gives it is there as it becomes cast (see
/// CR 601.2i), so the giver itself may be sacrificed for the cost but makes no copy.
#[test]
fn a_giver_sacrificed_for_its_own_casualty_makes_no_copy() {
    for (sacrificed, stack) in [(&LEADER, 1), (&ONE, 2)] {
        let mut g = game(&[&ONE]);
        let leader = g.give(g.me, LEADER.name, Zone::Battlefield);
        let one = (g.s.battlefield().iter().copied())
            .find(|&slot| slot != leader)
            .expect("the other creature");
        let spell = g.give(g.me, BOLT.name, Zone::Hand);
        let fodder = if sacrificed.name == LEADER.name {
            leader
        } else {
            one
        };
        assert_eq!(begin(&mut g, spell, PAID, &[fodder]), stack);
        assert_eq!(count(&g, sacrificed.name), 0);
    }
}

#[test]
fn a_flashback_cast_may_pay_for_it() {
    let mut g = game(&[&GIVER, &ONE]);
    let spell = g.give(g.me, LOOTING.name, Zone::Graveyard);
    assert_eq!(ways(&mut g, spell), [PAID, BOTH]);
    assert_eq!(begin(&mut g, spell, BOTH, &[]), 2);
    finish(&mut g);
    assert_eq!(lost(&g), 2);
    assert_eq!(g.s.object(spell).zone(), Zone::Exile);
}
