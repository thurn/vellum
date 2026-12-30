//! "During target player's next turn, creatures that player controls attack you if able." (see CR
//! 508.1d), beside other players to attack, and two rules that count a player's own attackers in such
//! a game. The attack picks are checked against the enumerating reference on every path.

use super::*;
use crate::facade::reference::verify_all_paths;

static ATTACK_YOU: RuleChange = RuleChange {
    players: Players::Target(SpecIx::new(0)),
    what: Governed::PlayersCreaturesAttackYouIfAble,
    when: When::AsUsual,
};
static NEXT_TURN: Effect = change_rule(&ATTACK_YOU, Duration::DuringTheirNextTurn);
static ANY_PLAYER: [TargetSpec; 1] = [TargetSpec::player()];
/// "{0}: During target player's next turn, creatures that player controls attack you if able."
static TAUNTS: Ability = Ability::activated(Cost::NONE)
    .targeting(&ANY_PLAYER)
    .effect(&NEXT_TURN);
pub(super) static TAUNTER: CardDef = vellum_card::card(
    "Test Taunter",
    &[Face::EMPTY.types(Types::ARTIFACT).abilities(&[TAUNTS])],
);
/// "This creature can't attack unless at least two other creatures attack.", and the same of blocking.
pub(super) static SQUAD: CardDef = vellum_card::card(
    "Test Squad",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UnlessOthers {
                attack: true,
                block: true,
                creatures: Objects::This,
                others: 2,
            },
            when: When::AsUsual,
        })])
        .power_toughness(2, 2)],
);
/// "If a creature you control attacks, this creature also attacks if able."
pub(super) static FOLLOWER: CardDef = vellum_card::card(
    "Test Follower",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttacksIfOthersAttack(Objects::This),
            when: When::AsUsual,
        })])
        .power_toughness(3, 4)],
);

const TAUNT_DECK: &Decklist = &[
    (20, "Test Land"),
    (4, "Test Bear"),
    (2, "Test Raider"),
    (2, "Test Taunter"),
    (1, "Test Walker"),
    (1, "Test Hedge"),
    (1, "Test Toll"),
    (3, "Test Squad"),
    (1, "Test Follower"),
];

const P1: Opt<Large> = Opt::AttackPlayer(Seat::P1);
const P2: Opt<Large> = Opt::AttackPlayer(Seat::P2);

/// P1's Taunter has just taunted P0, before a turn of `active`.
fn taunted(seats: usize, active: Seat) -> Pod {
    let mut g = pod_with(TAUNT_DECK, seats, active);
    let taunter = g.put(Seat::P1, "Test Taunter");
    g.resolve_at(taunter, &TAUNTS, Target::player(SpecIx::new(0), Seat::P0));
    g
}

fn attackers(g: &mut Pod) -> Decision<Large> {
    let d = g.pass_until(DecisionKind::Attacker);
    verify_all_paths(&g.s, &g.t);
    d
}

fn options(d: &Decision<Large>) -> Vec<Opt<Large>> {
    d.candidates.options().collect()
}

/// A creature that arrives after the effect began must attack P1 too, neither P2 nor P1's
/// planeswalker will do, and the turn after that asks nothing.
#[test]
fn every_creature_attacks_the_player_and_not_their_planeswalker() {
    let mut g = taunted(3, Seat::P2);
    let bear = g.put(Seat::P0, "Test Bear");
    g.enter(Seat::P1, "Test Walker");
    let late = g.put(Seat::P0, "Test Raider");
    let d = attackers(&mut g);
    assert_eq!(g.s.turn().active(), Seat::P0);
    assert_eq!(options(&d), [Opt::attack(bear), Opt::attack(late)]);
    g.pick(&d, Opt::attack(bear));
    // One player is left to attack and one creature to declare, so neither is asked.
    while g.s.turn().active() == Seat::P0 {
        for slot in [bear, late] {
            if let Some(target) = g.s.object(slot).attack_target() {
                assert_eq!(target, AttackTarget::Player(Seat::P1));
            }
        }
        let d = g.decide();
        assert_ne!(d.kind, DecisionKind::AttackTarget, "{d:?}");
        let first = d.candidates.option(Choice(0)).unwrap();
        g.pick(&d, first);
    }
    assert!(g.s.player(Seat::P1).life().to_i64() < g.s.player(Seat::P2).life().to_i64());
    loop {
        let d = g.pass_until(DecisionKind::Attacker);
        assert!(options(&d).contains(&Opt::Done), "{d:?}");
        if g.s.turn().active() == Seat::P0 {
            break;
        }
        g.pick(&d, Opt::Done);
    }
}

/// Said on the target's own turn, it waits for their next one.
#[test]
fn the_targets_present_turn_is_not_their_next() {
    let mut g = taunted(3, Seat::P0);
    let bear = g.put(Seat::P0, "Test Bear");
    let d = attackers(&mut g);
    assert_eq!(options(&d), [Opt::Done, Opt::attack(bear)]);
    g.pick(&d, Opt::attack(bear));
    assert_eq!(options(&g.decide()), [P1, P2]);
}

/// A ban on attacking P1 and a cost to attack them each leave the creature free to attack P2 or to
/// stay home.
#[test]
fn a_creature_that_cant_attack_the_player_for_free_is_free() {
    for bar in ["Test Hedge", "Test Toll"] {
        let mut g = taunted(3, Seat::P2);
        let bear = g.put(Seat::P0, "Test Bear");
        g.put(Seat::P1, bar);
        let d = attackers(&mut g);
        assert_eq!(options(&d), [Opt::Done, Opt::attack(bear)], "{bar}");
    }
}

/// The three count together whomever each attacks, and the follower may attack another player than the
/// others do.
#[test]
fn others_count_whomever_they_attack() {
    let mut g = pod_with(TAUNT_DECK, 3, Seat::P0);
    let squad = g.put(Seat::P0, "Test Squad");
    let bear = g.put(Seat::P0, "Test Bear");
    let follower = g.put(Seat::P0, "Test Follower");
    let d = attackers(&mut g);
    assert_eq!(options(&d).len(), 4, "{d:?}");
    g.pick(&d, Opt::attack(squad));
    let mut targets = [P1, P2, P1].into_iter();
    let mut whom = [None; 3];
    loop {
        let d = g.decide();
        for (at, slot) in [squad, bear, follower].into_iter().enumerate() {
            whom[at] = g.s.defending_player(slot).or(whom[at]);
        }
        if d.kind == DecisionKind::AttackTarget {
            g.pick(&d, targets.next().unwrap());
        } else if d.kind == DecisionKind::Attacker {
            assert!(!options(&d).contains(&Opt::Done), "{d:?}");
            let one = options(&d)[0];
            g.pick(&d, one);
        } else {
            break;
        }
    }
    assert_eq!(whom.iter().flatten().count(), 3);
    assert!(whom.contains(&Some(Seat::P1)) && whom.contains(&Some(Seat::P2)));
}

/// See CR 802.4b: P2's blocker is no company for P1's.
#[test]
fn another_defending_players_blockers_dont_count() {
    for bears in [1, 2] {
        let mut g = pod_with(TAUNT_DECK, 3, Seat::P0);
        let bears_of_p0 = ["Test Bear", "Test Bear"].map(|name| g.put(Seat::P0, name));
        let squad = g.put(Seat::P1, "Test Squad");
        for _ in 0..bears {
            g.put(Seat::P1, "Test Bear");
        }
        g.put(Seat::P2, "Test Bear");
        g.attack(&[(bears_of_p0[0], Seat::P1), (bears_of_p0[1], Seat::P2)]);
        let d = g.pass_until(DecisionKind::Blocker);
        assert_eq!(d.player, Seat::P1);
        verify_all_paths(&g.s, &g.t);
        assert_eq!(
            options(&d).contains(&Opt::Block(squad)),
            bears == 2,
            "{d:?}"
        );
    }
}
