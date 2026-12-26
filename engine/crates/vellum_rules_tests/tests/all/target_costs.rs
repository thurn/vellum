//! What spells cost for each target (see CR 601.2f), through test cards shaped like the two
//! abilities of a card that reduces its controller's costs and raises its opponents' by {1} for
//! each target.
//!
//! Implements: none. Exercises the numbers of targets offered, a discount that makes a spell
//! castable, and one creature named by two instances of "target".

use vellum_card::effect::build::{destroy, nth_target, sequence, target};
use vellum_card::{
    Ability, CardDef, Castings, Face, FaceIx, Filter, ManaCost, Players, RuleChange, SpellCost,
    TargetSpec, Types, Zone,
};

use super::LAND;
use super::cast::{Game, object_index};
use crate::facade::decision::Choice;
use crate::facade::ids::Slot;
use crate::facade::{CardTable, Decision, DecisionKind, Decklist, Opt, Profile};

static BREAK: CardDef = vellum_card::card(
    "Test Priced Break",
    &[Face {
        cost: ManaCost::new(0, [1, 0, 0, 0, 0, 0]),
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&TargetSpec::creature().range(0, 3))
            .effect(&destroy(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A {2}{W} instant with two instances of "target".
static PAIR: CardDef = vellum_card::card(
    "Test Priced Pair",
    &[Face {
        cost: ManaCost::new(2, [1, 0, 0, 0, 0, 0]),
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .targeting(&[TargetSpec::creature(), TargetSpec::creature()])
            .effect(&sequence(&[destroy(target()), destroy(nth_target(1))]))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CHEAPEN: CardDef = vellum_card::card(
    "Test Priced Cheapen",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessPerTarget(1),
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static TAX: CardDef = vellum_card::card(
    "Test Priced Tax",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::rule_change(&RuleChange::spell_costs(
            Players::EachOpponent,
            Filter::Any,
            SpellCost::MorePerTarget(1),
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static BEAR: CardDef = vellum_card::card(
    "Test Priced Bear",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &BREAK, &PAIR, &CHEAPEN, &TAX, &BEAR]);
const DECK: &Decklist = &[
    (24, LAND.name),
    (4, BREAK.name),
    (4, PAIR.name),
    (2, CHEAPEN.name),
    (2, TAX.name),
    (8, BEAR.name),
];

/// `spell` in hand, `lands` lands, and three bears on the other player's battlefield.
fn board(spell: &CardDef, lands: usize) -> (Game, Slot, Vec<Slot>, Vec<Slot>) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let spell = g.give(g.me, spell.name, Zone::Hand);
    let lands = (0..lands)
        .map(|_| g.give(g.me, LAND.name, Zone::Battlefield))
        .collect();
    let bears = (0..3)
        .map(|_| g.give(g.them, BEAR.name, Zone::Battlefield))
        .collect();
    (g, spell, lands, bears)
}

fn begin(g: &mut Game, slot: Slot) {
    g.pick(Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs: Castings::NONE,
    });
}

fn numbers(d: &Decision) -> Vec<u8> {
    (0..d.len())
        .filter_map(|i| match d.candidates.option(Choice::at(i)) {
            Some(Opt::Number(n)) => Some(n),
            _ => None,
        })
        .collect()
}

fn tapped(g: &Game, lands: &[Slot]) -> usize {
    lands.iter().filter(|&&l| g.s.object(l).is_tapped()).count()
}

/// {W} and {1} for each target: three lands pay for two targets, not three.
#[test]
fn a_tax_for_each_target_limits_the_targets_offered() {
    let (mut g, spell, _, _) = board(&BREAK, 3);
    g.give(g.them, TAX.name, Zone::Battlefield);
    begin(&mut g, spell);
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::TargetCount);
    assert_eq!(numbers(&d), [0, 1, 2]);
}

/// {2}{W} less {1} for each of two targets is {W}: one land casts it.
#[test]
fn a_discount_for_each_target_makes_a_spell_castable() {
    let (mut g, spell, lands, _) = board(&PAIR, 1);
    g.give(g.me, CHEAPEN.name, Zone::Battlefield);
    begin(&mut g, spell);
    while g.current().kind == DecisionKind::Target {
        // The second instance names another bear than the first, the last one offered.
        let last = g.current().len() - 1;
        g.choose(Choice::at(last));
    }
    assert_eq!(tapped(&g, &lands), 1);
}

/// One creature named by both instances of "target" is one target: {1}{W}.
#[test]
fn one_creature_targeted_twice_counts_once() {
    let (mut g, spell, lands, bears) = board(&PAIR, 2);
    g.give(g.me, CHEAPEN.name, Zone::Battlefield);
    begin(&mut g, spell);
    let offered = |g: &mut Game| {
        let d = g.current();
        let found = bears.iter().find_map(|&bear| object_index(&d, bear));
        found.expect("a bear is offered")
    };
    let first = offered(&mut g);
    let first = bears
        .iter()
        .copied()
        .find(|&bear| object_index(&g.current(), bear) == Some(first))
        .expect("the bear offered");
    while g.current().kind == DecisionKind::Target {
        let same = object_index(&g.current(), first).expect("the same bear is offered");
        g.choose(same);
    }
    assert_eq!(tapped(&g, &lands), 2);
}
