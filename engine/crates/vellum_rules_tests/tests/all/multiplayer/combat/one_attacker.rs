//! "Each opponent must attack you or a planeswalker you control with at least one creature each
//! combat if able." (CR 508.1d), in a game with other players to attack: a requirement of the whole
//! declaration, which counts beside those of each creature. The attack picks are checked against
//! the enumerating reference on every path in each game here.

use super::*;
use crate::facade::reference::verify_all_paths;

pub(super) static TROVE: CardDef = vellum_card::card(
    "Test Trove",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::EachOpponent,
            what: Governed::MustAttackYouOrPlaneswalkers,
            when: When::AsUsual,
        })])],
);

/// "No more than two creatures can attack each combat."
pub(super) static NARROWS: CardDef = vellum_card::card(
    "Test Narrows",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::CombatLimit {
                attackers: Some(2),
                blockers: None,
            },
            when: When::AsUsual,
        })])],
);

const P1: Opt<Large> = Opt::AttackPlayer(Seat::P1);
const P2: Opt<Large> = Opt::AttackPlayer(Seat::P2);

/// A game of `seats` seats in which P0 has a bear and another creature, and each of `hosts` a
/// Trove. One creature that must attack is declared without asking, so the second keeps the
/// declaration open. P1 has a creature, so that they are asked for blockers once they are attacked.
fn two_creatures(seats: usize, hosts: &[Seat]) -> (Pod, [Slot; 2]) {
    let mut g = pod(seats);
    let creatures = ["Test Bear", "Test Raider"].map(|name| g.put(Seat::P0, name));
    g.put(Seat::P1, "Test Bear");
    for &host in hosts {
        g.put(host, "Test Trove");
    }
    (g, creatures)
}

/// The attackers P0 is offered, after the reference has checked them.
fn attackers(g: &mut Pod) -> Decision<Large> {
    let d = g.pass_until(DecisionKind::Attacker);
    verify_all_paths(&g.s, &g.t);
    d
}

fn options(d: &Decision<Large>) -> Vec<Opt<Large>> {
    d.candidates.options().collect()
}

/// Declares `creature` and returns what it may attack.
fn aims(g: &mut Pod, d: &Decision<Large>, creature: Slot) -> Decision<Large> {
    g.pick(d, Opt::attack(creature));
    let aim = g.decide();
    assert_eq!(aim.kind, DecisionKind::AttackTarget);
    aim
}

/// The first creature may attack P2 while the other can still attack P1, which it then must.
#[test]
fn one_creature_must_attack_the_player_and_the_others_need_not() {
    let (mut g, [bear, other]) = two_creatures(3, &[Seat::P1]);
    let d = attackers(&mut g);
    assert_eq!(options(&d), [Opt::attack(bear), Opt::attack(other)]);
    let aim = aims(&mut g, &d, bear);
    assert_eq!(options(&aim), [P1, P2]);
    g.pick(&aim, P2);
    g.decide();
    assert_eq!(g.s.defending_player(bear), Some(Seat::P2));
    assert_eq!(g.s.defending_player(other), Some(Seat::P1));

    let (mut g, [bear, other]) = two_creatures(3, &[Seat::P1]);
    let d = attackers(&mut g);
    let aim = aims(&mut g, &d, bear);
    g.pick(&aim, P1);
    let d = g.decide();
    assert_eq!(options(&d), [Opt::Done, Opt::attack(other)]);
}

/// Attacking a planeswalker P1 controls obeys it, and one that P2 controls doesn't.
#[test]
fn a_planeswalker_of_the_players_will_do() {
    let (mut g, [bear, other]) = two_creatures(3, &[Seat::P1]);
    let walker = g.enter(Seat::P1, "Test Walker");
    let d = attackers(&mut g);
    let aim = aims(&mut g, &d, bear);
    g.pick(&aim, Opt::Defender(Some(walker)));
    let d = g.decide();
    assert_eq!(options(&d), [Opt::Done, Opt::attack(other)]);

    let (mut g, [bear, other]) = two_creatures(3, &[Seat::P1]);
    let another = g.enter(Seat::P2, "Test Walker");
    let d = attackers(&mut g);
    let aim = aims(&mut g, &d, bear);
    g.pick(&aim, Opt::Defender(Some(another)));
    g.decide();
    assert_eq!(g.s.defending_player(other), Some(Seat::P1));
}

/// Two players who each say it are two requirements, for two creatures.
#[test]
fn two_players_need_a_creature_each() {
    let (mut g, [bear, other]) = two_creatures(4, &[Seat::P1, Seat::P3]);
    let d = attackers(&mut g);
    assert_eq!(options(&d), [Opt::attack(bear), Opt::attack(other)]);
    let aim = aims(&mut g, &d, bear);
    assert_eq!(options(&aim), [P1, Opt::AttackPlayer(Seat::P3)]);
    g.pick(&aim, Opt::AttackPlayer(Seat::P3));
    g.decide();
    assert_eq!(g.s.defending_player(other), Some(Seat::P1));
}

/// A creature that P1 goaded obeys more by attacking P2, so the other creature is the one that
/// attacks P1. Alone, it obeys as much either way: attacking P1 obeys P1's one permanent, and
/// attacking P2 the second half of goad. A second permanent of P1's settles that.
#[test]
fn it_counts_beside_the_requirements_of_goad() {
    let (mut g, [bear, other]) = two_creatures(3, &[Seat::P1]);
    let goader = g.put(Seat::P1, "Test Goader");
    g.resolve(goader, &GOAD, Some(bear));
    let d = attackers(&mut g);
    assert_eq!(options(&d), [Opt::attack(bear), Opt::attack(other)]);
    g.pick(&d, Opt::attack(bear));
    g.decide();
    assert_eq!(g.s.defending_player(bear), Some(Seat::P2));
    assert_eq!(g.s.defending_player(other), Some(Seat::P1));

    for (troves, allowed) in [(1, vec![P1, P2]), (2, vec![P1])] {
        let mut g = pod(3);
        let bear = g.put(Seat::P0, "Test Bear");
        g.put(Seat::P1, "Test Bear");
        for _ in 0..troves {
            g.put(Seat::P1, "Test Trove");
        }
        let goader = g.put(Seat::P1, "Test Goader");
        g.resolve(goader, &GOAD, Some(bear));
        let mut d = g.decide();
        while d.kind == DecisionKind::Priority && !g.s.object(bear).is_attacking() {
            g.pick(&d, Opt::Pass);
            d = g.decide();
        }
        if allowed.len() == 1 {
            assert_eq!(g.s.defending_player(bear), Some(Seat::P1));
        } else {
            assert_eq!(options(&d), allowed);
        }
    }
}

/// CR 508.1d: "If a creature can't attack unless a player pays a cost, that player is not required
/// to pay that cost". Nor is a creature that can't attack P1 required to. P1's planeswalker costs
/// nothing, so with one the requirement stands.
#[test]
fn a_cost_or_a_ban_waives_it() {
    for keeper in ["Test Toll", "Test Hedge"] {
        let (mut g, [bear, other]) = two_creatures(3, &[Seat::P1]);
        g.put(Seat::P1, keeper);
        let d = attackers(&mut g);
        let all = [Opt::Done, Opt::attack(bear), Opt::attack(other)];
        assert_eq!(options(&d), all, "{keeper}");
        g.pick(&d, Opt::attack(bear));
        g.decide();
        assert_eq!(g.s.defending_player(bear), Some(Seat::P2), "{keeper}");
    }
    let (mut g, [bear, other]) = two_creatures(3, &[Seat::P1]);
    g.put(Seat::P1, "Test Toll");
    let walker = g.enter(Seat::P1, "Test Walker");
    let d = attackers(&mut g);
    assert_eq!(options(&d), [Opt::attack(bear), Opt::attack(other)]);
    let aim = aims(&mut g, &d, bear);
    g.pick(&aim, P2);
    g.decide();
    assert_eq!(
        g.s.object(other).attack_target(),
        Some(AttackTarget::Planeswalker(walker))
    );
}

/// Whoever has it attacks freely, and so does everyone in a game where nobody does.
#[test]
fn its_controller_attacks_freely() {
    let mut g = pod_from(3, Seat::P1);
    let bear = g.put(Seat::P1, "Test Bear");
    g.put(Seat::P1, "Test Trove");
    let d = attackers(&mut g);
    assert_eq!(options(&d), [Opt::Done, Opt::attack(bear)]);

    let (mut g, [bear, other]) = two_creatures(3, &[]);
    let d = attackers(&mut g);
    assert_eq!(
        options(&d),
        [Opt::Done, Opt::attack(bear), Opt::attack(other)]
    );
}

/// A creature may join a band that attacks P2 only while another can still attack P1.
#[test]
fn a_band_does_not_leave_the_player_unattacked() {
    for spare in [true, false] {
        let mut g = pod(3);
        let bear = g.put(Seat::P0, "Test Bear");
        let bander = g.put(Seat::P0, "Test Bander");
        let other = spare.then(|| g.put(Seat::P0, "Test Raider"));
        g.put(Seat::P1, "Test Trove");
        g.put(Seat::P1, "Test Bear");
        let in_band = |slot| Opt::Attack {
            slot,
            band: Some(bander),
        };
        let d = attackers(&mut g);
        g.pick(&d, in_band(bander));
        let aim = g.decide();
        g.pick(&aim, P2);
        let d = g.decide();
        if let Some(other) = other {
            assert!(options(&d).contains(&in_band(bear)), "{d:?}");
            g.pick(&d, in_band(bear));
            // The last creature attacks P1, and is declared without asking.
            g.decide();
            assert_eq!(g.s.defending_player(bear), Some(Seat::P2));
            assert_eq!(g.s.defending_player(other), Some(Seat::P1));
        } else {
            // The bear can't join, so it is declared attacking P1 without asking.
            assert_eq!(g.s.defending_player(bear), Some(Seat::P1));
        }
    }
}

/// Two tokens in one stack attack two players, which obeys four requirements. With no more than
/// two attackers, a creature that can only attack P2 would leave three at most, though it must
/// attack P2 itself.
#[test]
fn a_stack_of_tokens_has_a_creature_for_each_player() {
    use crate::facade::ids::SlotId as _;
    let mut g = pod(4);
    let bear = g.put(Seat::P0, "Test Bear");
    let attach = |g: &mut Pod, aura: Slot, to: Slot| {
        let [aura, to] = [aura, to].map(|slot| g.s.permanent(g.s.object_ref(slot)).unwrap());
        g.s.attach(aura, to);
        crate::facade::rederive(&mut g.s, &g.t).unwrap();
    };
    for host in [Seat::P1, Seat::P3] {
        g.put(host, "Test Trove");
        g.put(host, "Test Trove");
        g.put(host, "Test Warder");
        let charm = g.put(host, "Test Charm");
        attach(&mut g, charm, bear);
    }
    let theirs = g.put(Seat::P2, "Test Bear");
    let enemy = g.put(Seat::P1, "Test Enemy");
    attach(&mut g, enemy, theirs);
    g.put(Seat::P1, "Test Narrows");
    let tokens = (Slot::pool())
        .find(|&slot| g.s.object(slot).zone() == Zone::Nowhere)
        .unwrap();
    let human = vellum_kernel::query::Copiable::of_card(g.t.index_named("Test Human").unwrap());
    (g.s.make_token_stack(&g.t, tokens, Seat::P0, human, 2)).unwrap();
    g.s.board().place(tokens, Zone::Battlefield).unwrap();
    crate::facade::rederive(&mut g.s, &g.t).unwrap();

    let mut d = g.decide();
    while d.kind == DecisionKind::Priority {
        g.pick(&d, Opt::Pass);
        d = g.decide();
    }
    // The bear is not offered, so the first token is declared without asking.
    assert_eq!(d.kind, DecisionKind::AttackTarget, "{d:?}");
    assert!(!g.s.object(bear).is_attacking());
    assert_eq!(options(&d), [P1, Opt::AttackPlayer(Seat::P3)]);
}
