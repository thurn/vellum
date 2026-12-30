//! "If this creature attacks, all creatures you control attack if able." (CR 508.1d), beside the
//! restrictions and costs of an attack. The attack picks are checked against the enumerating reference
//! on every path in each game here.

use super::toll::{declare, offered};
use super::*;

pub(super) static LEADER: CardDef = vellum_card::card(
    "Test Leader",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(4, 3)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AllAttackIfThisDoes,
            when: When::AsUsual,
        })])],
);

/// P0 may attack with nothing or without the creature, and once it is declared the rest must follow.
#[test]
fn the_others_attack_only_with_it() {
    let mut g = pod_with(CHOSEN_DECK, 3, Seat::P0);
    let leader = g.put(Seat::P0, "Test Leader");
    let bear = g.put(Seat::P0, "Test Bear");
    g.put(Seat::P0, "Test Raider");
    let (done, attackers) = offered(&mut g);
    assert!(done && attackers.len() == 3);
    declare(&mut g, bear, Seat::P1);
    assert!(offered(&mut g).0, "a bear attacks alone");
    declare(&mut g, leader, Seat::P2);
    // One creature is left and must be declared, so only what it attacks is asked.
    assert_eq!(g.decide().kind, DecisionKind::AttackTarget);
}

/// It says nothing of the creatures another player controls, or of its controller's while another
/// player attacks.
#[test]
fn an_opponents_creature_asks_nothing() {
    let mut g = pod_with(CHOSEN_DECK, 3, Seat::P0);
    g.put(Seat::P1, "Test Leader");
    let bear = g.put(Seat::P0, "Test Bear");
    g.put(Seat::P0, "Test Raider");
    offered(&mut g);
    declare(&mut g, bear, Seat::P1);
    assert!(offered(&mut g).0);
}

/// CR 508.1c: a restriction still holds. With room for two attackers, any one other creature joins it.
#[test]
fn as_many_join_as_a_restriction_allows() {
    let mut g = pod_with(CHOSEN_DECK, 3, Seat::P0);
    g.put(Seat::P1, "Test Narrows");
    let leader = g.put(Seat::P0, "Test Leader");
    g.put(Seat::P0, "Test Bear");
    g.put(Seat::P0, "Test Raider");
    offered(&mut g);
    declare(&mut g, leader, Seat::P1);
    let (done, others) = offered(&mut g);
    assert!(!done);
    assert_eq!(others.len(), 2);
}

/// CR 508.1d: nobody has to pay a cost to attack.
#[test]
fn a_creature_that_attacks_only_at_a_cost_need_not_join() {
    let mut g = pod_with(CHOSEN_DECK, 3, Seat::P0);
    g.put(Seat::P0, "Test Relic");
    let leader = g.put(Seat::P0, "Test Leader");
    let payer = g.put(Seat::P0, "Test Payer");
    offered(&mut g);
    declare(&mut g, leader, Seat::P1);
    assert_eq!(offered(&mut g), (true, vec![payer]));
}

/// Two of them ask no more of the others than one does, and each makes the other attack.
#[test]
fn two_of_them_bring_each_other() {
    let mut g = pod_with(CHOSEN_DECK, 3, Seat::P0);
    let leader = g.put(Seat::P0, "Test Leader");
    let other = g.put(Seat::P0, "Test Leader");
    g.put(Seat::P0, "Test Bear");
    assert!(offered(&mut g).0);
    declare(&mut g, leader, Seat::P1);
    let (done, attackers) = offered(&mut g);
    assert!(!done && attackers.contains(&other));
}
