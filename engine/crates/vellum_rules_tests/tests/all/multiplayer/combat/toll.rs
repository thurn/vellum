//! "If a creature an opponent controls attacks, all creatures that opponent controls attack if able."
//! (CR 508.1d), beside the other requirements, restrictions and costs of an attack. The attack picks
//! are checked against the enumerating reference on every path in each game here.

use super::*;
use crate::facade::reference::verify_all_paths;

pub(super) static CURFEW: CardDef = vellum_card::card(
    "Test Curfew",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::EachOpponent,
            what: Governed::AllAttackIfAnyDoes,
            when: When::AsUsual,
        })])],
);

/// Whether P0 may end the declaration now, and the creatures P0 is offered, after the reference has
/// checked every declaration from the start of one.
fn offered(g: &mut Pod) -> (bool, Vec<Slot>) {
    let d = g.pass_until(DecisionKind::Attacker);
    if !(g.s.permanents().slots()).any(|slot| g.s.object(slot).is_attacking()) {
        verify_all_paths(&g.s, &g.t);
    }
    let attackers = (d.candidates.options())
        .filter_map(|option| match option {
            Opt::Attack { slot, .. } => Some(slot),
            _ => None,
        })
        .collect();
    (
        d.candidates.options().any(|option| option == Opt::Done),
        attackers,
    )
}

fn declare(g: &mut Pod, creature: Slot, player: Seat) {
    let d = g.decide();
    g.pick(&d, Opt::attack(creature));
    let aim = g.decide();
    g.pick(&aim, Opt::AttackPlayer(player));
}

/// P0 may attack with nothing. Once one creature is declared the other is too, whomever each of
/// them attacks: neither has to attack the enchantment's controller.
#[test]
fn every_creature_attacks_or_none_does() {
    let mut g = pod_with(CHOSEN_DECK, 3, Seat::P0);
    g.put(Seat::P1, "Test Curfew");
    let bear = g.put(Seat::P0, "Test Bear");
    let raider = g.put(Seat::P0, "Test Raider");
    let (done, attackers) = offered(&mut g);
    assert!(done && attackers.len() == 2);
    declare(&mut g, bear, Seat::P2);
    // One creature is left and must be declared, so only what it attacks is asked.
    let aim = g.decide();
    assert_eq!(aim.kind, DecisionKind::AttackTarget);
    g.pick(&aim, Opt::AttackPlayer(Seat::P1));
    assert_eq!(g.s.defending_player(bear), Some(Seat::P2));
    assert_eq!(g.s.defending_player(raider), Some(Seat::P1));
}

/// Its controller's own creatures are free to stay home.
#[test]
fn it_says_nothing_of_its_controllers_creatures() {
    let mut g = pod_with(CHOSEN_DECK, 3, Seat::P0);
    g.put(Seat::P0, "Test Curfew");
    let bear = g.put(Seat::P0, "Test Bear");
    g.put(Seat::P0, "Test Raider");
    offered(&mut g);
    declare(&mut g, bear, Seat::P1);
    assert!(offered(&mut g).0);
}

/// Another requirement to attack makes P0 attack, and then with everything. Two of the permanents
/// ask no more than one does.
#[test]
fn another_requirement_leaves_no_way_to_attack_with_nothing() {
    for curfews in [1, 2] {
        let mut g = pod_with(CHOSEN_DECK, 3, Seat::P0);
        for _ in 0..curfews {
            g.put(Seat::P1, "Test Curfew");
        }
        g.put(Seat::P1, "Test Trove");
        g.put(Seat::P0, "Test Bear");
        g.put(Seat::P0, "Test Raider");
        assert!(!offered(&mut g).0);
    }
}

/// CR 508.1c: a restriction still holds. Only two of three creatures can attack, any two of them.
#[test]
fn as_many_attack_as_a_restriction_allows() {
    let mut g = pod_with(CHOSEN_DECK, 3, Seat::P0);
    g.put(Seat::P1, "Test Curfew");
    g.put(Seat::P1, "Test Narrows");
    let bear = g.put(Seat::P0, "Test Bear");
    g.put(Seat::P0, "Test Raider");
    g.put(Seat::P0, "Test Bear");
    assert!(offered(&mut g).0);
    declare(&mut g, bear, Seat::P1);
    let (done, others) = offered(&mut g);
    assert!(!done);
    assert_eq!(others.len(), 2);
}

/// CR 508.1d: nobody has to pay a cost to attack. A creature that attacks only at one may stay home
/// though another attacks.
#[test]
fn a_creature_that_attacks_only_at_a_cost_need_not() {
    let mut g = pod_with(CHOSEN_DECK, 3, Seat::P0);
    g.put(Seat::P1, "Test Curfew");
    g.put(Seat::P0, "Test Relic");
    let bear = g.put(Seat::P0, "Test Bear");
    let payer = g.put(Seat::P0, "Test Payer");
    assert!(offered(&mut g).0);
    declare(&mut g, bear, Seat::P1);
    assert_eq!(offered(&mut g), (true, vec![payer]));
}
