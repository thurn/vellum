//! Costs to attack paid in life (see CR 508.1h), as "Creatures can't attack you or planeswalkers you
//! control unless their controller pays 2 life for each of those creatures." makes one.

use super::super::Game;
use super::{DECK, game_of, options, past_combat, tapped, to_attackers};
use crate::facade::ids::Slot;
use crate::facade::{DecisionKind, Opt};

/// A game in which the defending player has each of `theirs`, and the attacking player `life` life
/// and each of `mine`, whose slots are given too.
fn board(life: i16, theirs: &[&'static str], mine: &[&'static str]) -> (Game, Vec<Slot>) {
    let mut deck = DECK.to_vec();
    deck.extend([(2, "Thorn"), (2, "Gate")]);
    let mut g = game_of(&deck, 1);
    for &name in theirs {
        g.put(g.defender(), name);
    }
    let mine = mine.iter().map(|&name| g.put(g.attacker, name)).collect();
    g.s.board().set_life(g.attacker, life);
    (g, mine)
}

#[test]
fn each_attacker_costs_two_life_and_no_mana() {
    let (mut g, mine) = board(20, &["Thorn"], &["Plain", "Plain", "Isle"]);
    to_attackers(&mut g);
    g.pick(DecisionKind::Attacker, Opt::attack(mine[0]));
    g.pick(DecisionKind::Attacker, Opt::attack(mine[1]));
    g.finish_combat();
    assert_eq!(g.life(g.attacker), 16);
    assert_eq!(g.life(g.defender()), 16);
    assert!(!tapped(&g, mine[2]));
}

/// "A player can't pay more life than they have" (see CR 119.4): 3 life pays for one attacker.
#[test]
fn no_more_attackers_are_offered_than_the_life_pays_for() {
    let (mut g, mine) = board(3, &["Thorn"], &["Plain", "Plain"]);
    let d = to_attackers(&mut g);
    // The two alike are offered as one.
    assert_eq!(options(&d), [Opt::Done, Opt::attack(mine[0])]);
    g.pick(DecisionKind::Attacker, Opt::attack(mine[0]));
    g.finish_combat();
    assert_eq!(g.life(g.attacker), 1);
    assert!(!tapped(&g, mine[1]));
    assert_eq!(g.life(g.defender()), 18);
}

/// Two of them cost 4 life for each creature, which 3 life can't pay.
#[test]
fn two_costs_in_life_add_up() {
    let (mut g, mine) = board(3, &["Thorn", "Thorn"], &["Plain"]);
    past_combat(&mut g);
    assert!(!tapped(&g, mine[0]));
    assert_eq!(g.life(g.defender()), 20);

    let (mut g, mine) = board(5, &["Thorn", "Thorn"], &["Plain"]);
    to_attackers(&mut g);
    g.pick(DecisionKind::Attacker, Opt::attack(mine[0]));
    g.finish_combat();
    assert!(tapped(&g, mine[0]));
    assert_eq!(g.life(g.attacker), 1);
}

/// Beside a cost of {1}, both are owed: life can't stand in for the mana, or the mana for the life.
#[test]
fn a_cost_in_life_is_owed_beside_one_in_mana() {
    let (mut g, mine) = board(20, &["Thorn", "Gate"], &["Plain", "Plain", "Isle"]);
    to_attackers(&mut g);
    g.pick(DecisionKind::Attacker, Opt::attack(mine[0]));
    g.finish_combat();
    assert_eq!(g.life(g.attacker), 18);
    assert!(tapped(&g, mine[2]) && !tapped(&g, mine[1]));

    let (mut g, mine) = board(1, &["Thorn", "Gate"], &["Plain", "Isle"]);
    past_combat(&mut g);
    assert!(!tapped(&g, mine[0]) && !tapped(&g, mine[1]));
}

/// No requirement makes a player pay the life (see CR 508.1d).
#[test]
fn a_creature_that_must_attack_may_stay_home() {
    let (mut g, mine) = board(20, &["Thorn"], &["Reckless"]);
    let d = to_attackers(&mut g);
    assert_eq!(options(&d), [Opt::Done, Opt::attack(mine[0])]);
    g.pick(DecisionKind::Attacker, Opt::Done);
    g.finish_combat();
    assert_eq!(g.life(g.attacker), 20);
}
