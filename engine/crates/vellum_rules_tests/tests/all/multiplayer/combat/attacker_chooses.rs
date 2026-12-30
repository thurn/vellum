//! "The attacking player chooses how each creature blocks each combat."
//! ([`Governed::AttackerChoosesBlocks`]) of an enchantment, for every defending player and on every
//! turn, beside an effect that names another player.

use crate::facade::card::ManaCost;
use crate::facade::state::Pending;

use super::*;

static BLOCKS: RuleChange = RuleChange {
    players: Players::EachPlayer,
    what: Governed::AttackerChoosesBlocks,
    when: When::AsUsual,
};
static PLANS: CardDef = vellum_card::card(
    "Test Plans",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&BLOCKS)])],
);
/// "Creatures can't block unless their controller pays {1} for each of those creatures."
static ONE_EACH: RuleChange = RuleChange {
    players: Players::EachPlayer,
    what: Governed::BlockCost(ManaCost::generic(1)),
    when: When::AsUsual,
};
static TOLL: CardDef = vellum_card::card(
    "Test Block Toll",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&ONE_EACH)])],
);
static TABLE: CardTable = CardTable::new(&[
    &LAND,
    &BEAR,
    &RAIDER,
    &HUMAN,
    &PLANS,
    &TOLL,
    &super::chooser::CHIEF,
]);
const HELD: &Decklist = &[
    (20, "Test Land"),
    (4, "Test Bear"),
    (1, "Test Raider"),
    (2, "Test Plans"),
    (1, "Test Block Toll"),
    (1, "Test Chief"),
];

/// Every declaration of blockers asked for in this combat, as whose creatures they are and who
/// chooses, answered with no blocks.
fn declared(g: &mut Pod) -> Vec<(Seat, Seat)> {
    let mut asked = Vec::new();
    loop {
        let d = g.decide();
        if g.s.turn().step() > TurnStep::DeclareBlockers || g.s.turn().number() > 1 {
            return asked;
        }
        match d.kind {
            DecisionKind::Priority => g.pick(&d, Opt::Pass),
            DecisionKind::Blocker => {
                asked.push((d.player, d.decider));
                g.pick(&d, Opt::Done);
            }
            _ => panic!("unexpected {d:?}"),
        }
    }
}

/// The active player answers for each defending player in turn order, whoever controls the
/// enchantment and on whosever turn.
#[test]
fn the_active_player_chooses_for_each_defending_player_in_turn_order() {
    for controller in [Seat::P0, Seat::P2] {
        for active in [Seat::P0, Seat::P1] {
            let mut g = pod_of(&TABLE, HELD, 3, active);
            g.put(controller, "Test Plans");
            let defenders: Vec<Seat> = (g.s.players_in_turn_order(g.s.players()))
                .filter(|&p| p != active)
                .collect();
            let attacks: Vec<_> = (defenders.iter())
                .map(|&defender| {
                    g.put(defender, "Test Bear");
                    (g.put(active, "Test Bear"), defender)
                })
                .collect();
            g.attack(&attacks);
            let expected: Vec<_> = defenders.iter().map(|&player| (player, active)).collect();
            assert_eq!(
                declared(&mut g),
                expected,
                "{controller:?} on {active:?}'s turn"
            );
        }
    }
}

/// An effect that names a player and began later wins, and a later enchantment wins over the effect
/// ([CR 613.7]).
///
/// [CR 613.7]: https://yawgatog.com/resources/magic-rules/#R6137
#[test]
fn the_later_of_two_that_say_who_chooses_is_obeyed() {
    for plans_first in [true, false] {
        let mut g = pod_of(&TABLE, HELD, 3, Seat::P0);
        let chief = g.put(Seat::P2, "Test Chief");
        if plans_first {
            g.put(Seat::P1, "Test Plans");
        }
        g.resolve(chief, &super::chooser::COMMAND, None);
        if !plans_first {
            g.put(Seat::P1, "Test Plans");
        }
        let first = g.put(Seat::P0, "Test Bear");
        let second = g.put(Seat::P0, "Test Raider");
        g.put(Seat::P1, "Test Bear");
        g.attack(&[(first, Seat::P1), (second, Seat::P1)]);
        let d = loop {
            let d = g.decide();
            if d.kind != DecisionKind::Priority {
                break d;
            }
            g.pick(&d, Opt::Pass);
        };
        let chooser = if plans_first { Seat::P2 } else { Seat::P0 };
        assert!(
            matches!(d.kind, DecisionKind::Blocker | DecisionKind::BlockTarget),
            "{d:?}"
        );
        assert_eq!((d.player, d.decider), (Seat::P1, chooser));
    }
}

/// The creature's controller, not the attacking player, pays to block and may refuse.
#[test]
fn the_blocking_creatures_controller_pays_for_the_block() {
    let mut g = pod_of(&TABLE, HELD, 3, Seat::P0);
    g.put(Seat::P0, "Test Plans");
    g.put(Seat::P0, "Test Block Toll");
    let attacker = g.put(Seat::P0, "Test Bear");
    let blocker = g.put(Seat::P1, "Test Bear");
    g.put(Seat::P1, "Test Land");
    g.attack(&[(attacker, Seat::P1)]);
    let d = g.pass_until(DecisionKind::Blocker);
    assert_eq!((d.player, d.decider), (Seat::P1, Seat::P0));
    g.pick(&d, Opt::Block(blocker));
    let mut d = g.decide();
    while matches!(d.kind, DecisionKind::Blocker | DecisionKind::BlockTarget) {
        assert_eq!(d.decider, Seat::P0);
        g.pick(&d, Opt::Done);
        d = g.decide();
    }
    assert!(
        matches!(g.s.pending(), Pending::AgreeToBlock { .. }),
        "{d:?}"
    );
    assert_eq!((d.decider, d.kind), (Seat::P1, DecisionKind::YesNo));
}
