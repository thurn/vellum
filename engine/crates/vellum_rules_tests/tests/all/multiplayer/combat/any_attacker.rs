//! "Each opponent must attack with at least one creature each combat if able." (CR 508.1d): a
//! requirement of the whole declaration that any attacker obeys, whomever it attacks. The attack
//! picks are checked against the enumerating reference on every path in each game here.

use super::*;
use crate::facade::reference::verify_all_paths;

pub(super) static MUSTER: CardDef = vellum_card::card(
    "Test Muster",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::EachOpponent,
            what: Governed::AtLeastOneAttacker,
            when: When::AsUsual,
        })])],
);

const MUSTER_DECK: &Decklist = &[
    (20, "Test Land"),
    (4, "Test Bear"),
    (2, "Test Raider"),
    (2, "Test Muster"),
    (1, "Test Trove"),
    (1, "Test Toll"),
    (1, "Test Hedge"),
    (1, "Test Curfew"),
    (1, "Test Gate"),
    (1, "Test Goader"),
    (2, "Test Flunky"),
    (1, "Test Hermit"),
];

fn muster(seats: usize) -> Pod {
    let mut g = pod_with(MUSTER_DECK, seats, Seat::P0);
    g.put(Seat::P1, "Test Muster");
    // Asked for blockers once P1 is attacked.
    g.put(Seat::P1, "Test Bear");
    g
}

/// The first attacker decision, once the reference has checked every declaration from it: whether
/// P0 may attack with nothing, and the decision.
fn offered(g: &mut Pod) -> (bool, Decision<Large>) {
    let d = g.pass_until(DecisionKind::Attacker);
    verify_all_paths(&g.s, &g.t);
    let done = d.candidates.options().any(|option| option == Opt::Done);
    (done, d)
}

/// Neither creature is the one that has to attack, and the attack may be on a player who has nothing
/// to do with the requirement. Then the other creature may stay home. A second enchantment, or one of
/// another opponent, asks no more.
#[test]
fn one_attacker_of_any_player_will_do() {
    for more in [&[][..], &[Seat::P1], &[Seat::P2]] {
        let mut g = muster(3);
        for &other in more {
            g.put(other, "Test Muster");
        }
        let bear = g.put(Seat::P0, "Test Bear");
        let raider = g.put(Seat::P0, "Test Raider");
        let (done, d) = offered(&mut g);
        assert!(!done);
        assert_attack_choices(&d, &[Opt::attack(bear), Opt::attack(raider)]);
        g.pick(&d, Opt::attack(bear));
        let aim = g.decide();
        let aims: Vec<_> = aim.candidates.options().collect();
        assert_eq!(
            aims,
            [Opt::AttackPlayer(Seat::P1), Opt::AttackPlayer(Seat::P2)]
        );
        g.pick(&aim, Opt::AttackPlayer(Seat::P2));
        let d = g.decide();
        assert_attack_choices(&d, &[Opt::Done, Opt::attack(raider)]);
    }
}

/// Its controller attacks freely.
#[test]
fn it_asks_nothing_of_its_controller() {
    let mut g = pod_with(MUSTER_DECK, 3, Seat::P0);
    g.put(Seat::P0, "Test Muster");
    g.put(Seat::P0, "Test Bear");
    assert!(offered(&mut g).0);
}

/// A player who can't be attacked, or only at a cost, leaves the other to attack.
#[test]
fn a_creature_that_can_attack_one_player_for_free_must() {
    for keeper in ["Test Toll", "Test Hedge"] {
        let mut g = muster(3);
        g.put(Seat::P1, keeper);
        g.put(Seat::P0, "Test Bear");
        g.put(Seat::P0, "Test Raider");
        assert!(!offered(&mut g).0, "{keeper}");
    }
}

/// CR 508.1d: "If a creature can't attack unless a player pays a cost, that player is not required
/// to pay that cost".
#[test]
fn nobody_has_to_pay() {
    let mut g = muster(2);
    g.put(Seat::P1, "Test Toll");
    for _ in 0..4 {
        g.put(Seat::P0, "Test Land");
    }
    let bear = g.put(Seat::P0, "Test Bear");
    let (done, d) = offered(&mut g);
    assert!(done);
    assert!(
        d.candidates
            .options()
            .any(|option| option == Opt::attack(bear))
    );
}

/// P1 has room for one attacker and attacking P2 costs mana, so two creatures that can't attack
/// alone could attack only if P0 paid for one of them.
#[test]
fn nobody_has_to_pay_for_the_company_of_a_free_attacker() {
    let mut g = muster(3);
    g.put(Seat::P1, "Test Gate");
    g.put(Seat::P2, "Test Toll");
    for _ in 0..4 {
        g.put(Seat::P0, "Test Land");
    }
    g.put(Seat::P0, "Test Flunky");
    g.put(Seat::P0, "Test Flunky");
    assert!(offered(&mut g).0);
}

/// A creature that can't attack alone has to only with another, and one that only attacks alone
/// will do.
#[test]
fn restrictions_on_company_are_respected() {
    let mut g = muster(3);
    g.put(Seat::P0, "Test Flunky");
    g.put(Seat::P0, "Test Flunky");
    // The two are alike and one must attack, so it is declared without asking.
    let aim = g.pass_until(DecisionKind::AttackTarget);
    g.pick(&aim, Opt::AttackPlayer(Seat::P2));
    let aim = g.decide();
    assert_eq!(aim.kind, DecisionKind::AttackTarget);

    let mut g = muster(3);
    g.put(Seat::P0, "Test Flunky");
    g.put(Seat::P0, "Test Bear");
    assert!(!offered(&mut g).0);

    let mut g = muster(3);
    g.put(Seat::P0, "Test Hermit");
    g.put(Seat::P0, "Test Bear");
    assert!(!offered(&mut g).0);
}

/// "If a creature an opponent controls attacks, all ... attack if able" lets nobody attack, which
/// this doesn't. The requirement of one creature, and to attack one player, count beside it.
#[test]
fn it_counts_beside_the_other_requirements() {
    for other in ["Test Curfew", "Test Trove", "Test Gate"] {
        let mut g = muster(3);
        g.put(Seat::P1, other);
        g.put(Seat::P0, "Test Bear");
        g.put(Seat::P0, "Test Raider");
        assert!(!offered(&mut g).0, "{other}");
    }
    let mut g = muster(3);
    let bear = g.put(Seat::P0, "Test Bear");
    g.put(Seat::P0, "Test Raider");
    let goader = g.put(Seat::P1, "Test Goader");
    g.resolve(goader, &GOAD, Some(bear));
    assert!(!offered(&mut g).0);
}
