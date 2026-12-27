//! Phyrexian symbols in costs to attack (see CR 508.1h, CR 107.4f): any number of them, each paid
//! with one mana of its color or with 2 life.

use super::super::Game;
use super::{choose, options, to_attackers};
use crate::facade::card::{Ability, CardDef, Face, ManaSet, Players, RuleChange, Types};
use crate::facade::ids::Slot;
use crate::facade::{
    CardTable, Choice, DecisionKind, Decklist, GameTable, Opt, Replay, Step, apply, next,
};
use vellum_card::{Governed, Purpose, When, mana};
use vellum_kernel::UnsignedNumber as _;
use vellum_kernel::format::Format;

static ANNEX_RULE: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::AttackCostWithPlaneswalkers(mana("{W/P}")),
    when: When::AsUsual,
};

static ANNEX: CardDef = vellum_card::card(
    "Annex",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::rule_change(&ANNEX_RULE)])],
);
static PLAIN: CardDef = vellum_card::card(
    "Plain",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::tap_for_mana(ManaSet {
            colors: 1,
            amount: 1,
        })])],
);
static BEAR: CardDef = vellum_card::card(
    "Bear",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(2, 2)],
);

static CARDS: CardTable = CardTable::new(&[&ANNEX, &PLAIN, &BEAR]);
const DECK: &Decklist = &[(4, "Annex"), (10, "Plain"), (10, "Bear")];

/// A game in which the defending player has `annexes`, and the attacking player `plains` and
/// `bears`.
fn board(annexes: usize, plains: usize, bears: usize) -> (Game, Vec<Slot>, Vec<Slot>) {
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).expect("annex table");
    let mut g = Game::with_table(t, 1);
    for _ in 0..annexes {
        g.put(g.defender(), "Annex");
    }
    let plains = (0..plains).map(|_| g.put(g.attacker, "Plain")).collect();
    let bears = (0..bears).map(|_| g.put(g.attacker, "Bear")).collect();
    (g, plains, bears)
}

/// Declares every creature in `bears` that is offered, then finishes the declaration.
fn attack_with(g: &mut Game, bears: &[Slot]) {
    let mut d = to_attackers(g);
    for &bear in bears {
        choose(g, &d, Opt::attack(bear));
        d = match next(&mut g.s, &g.t, &mut g.x, &mut Replay) {
            Step::Decide(d) => d,
            Step::Over(o) => panic!("the game ended: {o:?}"),
        };
        if d.kind != DecisionKind::Attacker {
            return;
        }
    }
    choose(g, &d, Opt::Done);
}

/// The numbers of symbols the open question offers to pay with life.
fn life_choices(g: &mut Game) -> Vec<u64> {
    let Step::Decide(d) = next(&mut g.s, &g.t, &mut g.x, &mut Replay) else {
        panic!("the game ended");
    };
    assert_eq!(d.prompt.purpose, Purpose::PhyrexianCost, "{d:?}");
    options(&d)
        .into_iter()
        .map(|o| match o {
            Opt::Number(n) => n.to_u64(),
            _ => panic!("a number: {o:?}"),
        })
        .collect()
}

fn pay_life_for(g: &mut Game, symbols: usize) {
    apply(
        &mut g.s,
        &g.t,
        &mut g.x,
        &mut Replay,
        Choice(symbols as u16),
    );
    g.finish_combat();
}

/// More attackers than a cost holds Phyrexian symbols: two of the five symbols can be paid with
/// the Plains, so at least three are paid with life.
#[test]
fn five_attackers_pay_with_mana_and_life() {
    let (mut g, plains, bears) = board(1, 2, 5);
    attack_with(&mut g, &bears);
    assert_eq!(life_choices(&mut g), [3, 4, 5]);
    pay_life_for(&mut g, 0);
    assert_eq!(g.s.player(g.attacker).life(), 14);
    assert!(plains.iter().all(|&slot| g.s.object(slot).is_tapped()));
    assert_eq!(g.s.player(g.defender()).life(), 10);
}

#[test]
fn every_symbol_may_be_paid_with_life() {
    let (mut g, plains, bears) = board(1, 2, 4);
    attack_with(&mut g, &bears);
    assert_eq!(life_choices(&mut g), [2, 3, 4]);
    pay_life_for(&mut g, 2);
    assert_eq!(g.s.player(g.attacker).life(), 12);
    assert!(plains.iter().all(|&slot| !g.s.object(slot).is_tapped()));
}

#[test]
fn two_annexes_cost_two_symbols_a_creature() {
    let (mut g, _, bears) = board(2, 1, 2);
    attack_with(&mut g, &bears);
    assert_eq!(life_choices(&mut g), [3, 4]);
    pay_life_for(&mut g, 1);
    assert_eq!(g.s.player(g.attacker).life(), 12);
}

#[test]
fn a_creature_that_neither_mana_nor_life_pays_for_is_not_offered() {
    let (mut g, _, bears) = board(1, 0, 1);
    g.s.board().set_life(g.attacker, 1);
    let Step::Decide(d) = next(&mut g.s, &g.t, &mut g.x, &mut Replay) else {
        panic!("the game ended");
    };
    assert!(!options(&d).contains(&Opt::attack(bears[0])), "{d:?}");
}
