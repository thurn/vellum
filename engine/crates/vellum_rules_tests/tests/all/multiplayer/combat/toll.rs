//! "If a creature an opponent controls attacks, all creatures that opponent controls attack if able."
//! (CR 508.1d), beside the other requirements, restrictions and costs of an attack. The attack picks
//! are checked against the enumerating reference on every path in each game here.

use super::*;
use crate::facade::reference::verify_all_paths;
use vellum_card::CounterKind;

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
pub(super) fn offered(g: &mut Pod) -> (bool, Vec<Slot>) {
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

pub(super) fn declare(g: &mut Pod, creature: Slot, player: Seat) {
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

const MAGNETIC: Filter = Filter::WithCounter(Some(CounterKind::Magnet));
/// "If a creature with a magnet counter on it attacks, all creatures with magnet counters on them
/// attack if able."
pub(super) static WEB: CardDef = vellum_card::card(
    "Test Web",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::AllAttackIfAnyMatchingDoes(MAGNETIC),
            when: When::AsUsual,
        })])],
);
const WEB_DECK: &Decklist = &[
    (19, "Test Land"),
    (4, "Test Bear"),
    (2, "Test Raider"),
    (2, "Test Web"),
    (1, "Test Payer"),
    (1, "Test Narrows"),
    (1, "Test Leader"),
];

// Include no attack cost parts so the per-player limit uses the crowded search.
const CROWDED_WEB_DECK: &Decklist = &[
    (20, "Test Land"),
    (2, "Test Bear"),
    (2, "Test Raider"),
    (2, "Test Web"),
    (2, "Test Gate"),
    (1, "Test Exile"),
];

/// P0's Bear, with a magnet counter on each of the two and of the Raider that `magnets` says, and a
/// Web of each player in `webs`.
fn magnets(webs: &[Seat], magnets: [bool; 3]) -> (Pod, [Slot; 3]) {
    let mut g = pod_with(WEB_DECK, 3, Seat::P0);
    for &player in webs {
        g.put(player, "Test Web");
    }
    let creatures = put_magnets(&mut g, ["Test Bear", "Test Bear", "Test Raider"], magnets);
    (g, creatures)
}

fn put_magnets(g: &mut Pod, names: [&str; 3], magnets: [bool; 3]) -> [Slot; 3] {
    let creatures = names.map(|name| g.put(Seat::P0, name));
    for (&slot, magnet) in creatures.iter().zip(magnets) {
        if magnet {
            g.s.board()
                .set_counters(slot, CounterKind::Magnet, 1)
                .unwrap();
        }
    }
    crate::facade::rederive(&mut g.s, &g.t).unwrap();
    creatures
}

#[test]
fn a_matching_creature_can_take_the_only_place() {
    let mut g = pod_with(CROWDED_WEB_DECK, 2, Seat::P0);
    g.put(Seat::P0, "Test Web");
    g.put(Seat::P1, "Test Gate");
    let [first, second, required] = put_magnets(
        &mut g,
        ["Test Bear", "Test Raider", "Test Exile"],
        [true, true, false],
    );

    // Each single attacker obeys one requirement. Ending without one obeys none.
    let (done, attackers) = offered(&mut g);
    assert!(!done);
    assert_eq!(attackers.len(), 3);
    assert!(
        [first, second, required]
            .iter()
            .all(|slot| attackers.contains(slot))
    );
}

#[test]
fn matching_creatures_cannot_share_two_places_with_the_other_attacker() {
    let mut g = pod_with(CROWDED_WEB_DECK, 3, Seat::P0);
    g.put(Seat::P0, "Test Web");
    g.put(Seat::P0, "Test Web");
    g.put(Seat::P1, "Test Gate");
    g.put(Seat::P2, "Test Gate");
    let [first, second, required] = put_magnets(
        &mut g,
        ["Test Bear", "Test Raider", "Test Exile"],
        [true, true, false],
    );

    // Two matching attackers can obey four requirements. The required attacker can go alone
    // because its attack sets off neither Web.
    let (done, attackers) = offered(&mut g);
    assert!(!done);
    assert_eq!(attackers.len(), 3);
    assert!(
        [first, second, required]
            .iter()
            .all(|slot| attackers.contains(slot))
    );
}

/// Whoever controls the Web, and however many there are, one attacker with a counter brings the
/// others with one along, and leaves the rest free.
#[test]
fn matching_creatures_attack_together() {
    for webs in [
        &[Seat::P0][..],
        &[Seat::P1],
        &[Seat::P0, Seat::P0],
        &[Seat::P1, Seat::P2],
    ] {
        let (mut g, [bear, free, raider]) = magnets(webs, [true, false, true]);
        let (done, attackers) = offered(&mut g);
        assert!(done && attackers.len() == 3, "{webs:?}");
        declare(&mut g, bear, Seat::P2);
        let (done, attackers) = offered(&mut g);
        assert!(!done, "{webs:?}");
        assert!(attackers.contains(&raider), "{webs:?}");
        declare(&mut g, raider, Seat::P1);
        assert_eq!(offered(&mut g), (true, vec![free]), "{webs:?}");
    }
}

/// "If this creature attacks, all creatures you control attack if able." of a creature without a
/// counter still holds once one with a counter attacks: every creature must follow.
#[test]
fn a_creature_that_brings_every_other_does_so_beside_a_web() {
    let (mut g, [bear, ..]) = magnets(&[Seat::P0], [true, false, false]);
    let leader = g.put(Seat::P0, "Test Leader");
    assert!(offered(&mut g).0);
    declare(&mut g, leader, Seat::P1);
    assert!(!offered(&mut g).0);
    declare(&mut g, bear, Seat::P1);
    let (done, others) = offered(&mut g);
    assert!(!done);
    assert_eq!(others.len(), 2);
}

/// One without a counter sets nothing off.
#[test]
fn a_creature_that_does_not_match_attacks_alone() {
    let (mut g, [bear, other, raider]) = magnets(&[Seat::P0], [true, true, false]);
    offered(&mut g);
    declare(&mut g, raider, Seat::P1);
    let (done, attackers) = offered(&mut g);
    assert!(done);
    assert!(attackers.contains(&bear) || attackers.contains(&other));
}

/// A tapped creature with a counter can't attack, so it holds nobody back.
#[test]
fn a_matching_creature_that_cant_attack_is_left_behind() {
    let (mut g, [bear, other, raider]) = magnets(&[Seat::P0], [true, true, true]);
    g.s.board().set_tapped(other, true);
    offered(&mut g);
    declare(&mut g, bear, Seat::P1);
    let aim = g.decide();
    assert_eq!(aim.kind, DecisionKind::AttackTarget);
    g.pick(&aim, Opt::AttackPlayer(Seat::P1));
    assert!(g.s.object(raider).is_attacking());
    assert!(!g.s.object(other).is_attacking());
}
