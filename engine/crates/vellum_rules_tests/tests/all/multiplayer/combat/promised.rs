//! "Each player puts a vow counter on a creature they control and sacrifices the rest. Each of those
//! creatures can't attack you or planeswalkers you control for as long as it has a vow counter on
//! it", with other players to attack (CR 508.1c, CR 611.2b), who put each of those counters
//! (`Filter::PutCounterOnThisTurn`), and damage to a random opponent.

use super::*;
use crate::facade::chance::{Chance, Random};
use crate::facade::filter::Evaluate as _;
use vellum_card::effect::build::{each_player, put_counter_and_sacrifice_rest, sequence};
use vellum_card::{CounterKind, Recipients, Words};

static PROMISE: Ability = Ability::activated(Cost::NONE).effect(&sequence(&[
    put_counter_and_sacrifice_rest(
        each_player(),
        Filter::Types(Types::CREATURE),
        CounterKind::Vow,
    ),
    change_rule(
        &RuleChange {
            players: Players::You,
            what: Governed::AttackYouOrYourPlaneswalkers(Objects::Those),
            when: When::Never,
        },
        Duration::WhileAffectedHas(CounterKind::Vow),
    ),
]));
pub(super) static OATH: CardDef = vellum_card::card(
    "Test Oath",
    &[Face::EMPTY.types(Types::ARTIFACT).abilities(&[PROMISE])],
);

/// "This artifact deals 3 damage to a random opponent."
static SHOT: Ability = Ability::activated(Cost::NONE).effect(&Effect::DealDamage {
    to: Recipients::RandomOpponent,
    amount: Amount::Fixed(3),
});
pub(super) static DUELIST: CardDef = vellum_card::card(
    "Test Duelist",
    &[Face::EMPTY.types(Types::ARTIFACT).abilities(&[SHOT])],
);

/// "You gain 1 life for each permanent that you've put a counter on this turn."
static COUNTS: Ability = Ability::activated(Cost::NONE).effect(&Effect::GainLife {
    player: you(),
    amount: Amount::Count(&permanents(Filter::PutCounterOnThisTurn)),
});
pub(super) static LEDGER: CardDef = vellum_card::card(
    "Test Ledger",
    &[Face::EMPTY.types(Types::ARTIFACT).abilities(&[COUNTS])],
);

const PROMISED: &Decklist = &[
    (20, "Test Land"),
    (4, "Test Bear"),
    (2, "Test Raider"),
    (1, "Test Walker"),
    (1, "Test Oath"),
    (1, "Test Duelist"),
    (1, "Test Ledger"),
];

/// P1's Oath, resolved while P0 and P1 each control one Bear, in `active`'s turn of three seats.
fn sworn(active: Seat) -> (Pod, Slot) {
    let mut g = pod_with(PROMISED, 3, active);
    let bear = g.put(Seat::P0, "Test Bear");
    g.put(Seat::P1, "Test Bear");
    g.enter(Seat::P1, "Test Walker");
    g.put(Seat::P1, "Test Ledger");
    let oath = g.put(Seat::P1, "Test Oath");
    g.resolve(oath, &PROMISE, None);
    assert_eq!(g.s.counters(bear).get(CounterKind::Vow), 1u8.into());
    (g, bear)
}

/// The players and permanents `attacker` may attack, once P0 is asked about it.
fn aims(g: &mut Pod, attacker: Slot) -> Vec<Opt<Large>> {
    let d = g.pass_until(DecisionKind::Attacker);
    g.pick(&d, Opt::attack(attacker));
    g.decide().candidates.options().collect()
}

/// CR 508.1c: neither P1, whose effect it is, nor their planeswalker is left to attack.
#[test]
fn a_promise_keeps_the_creature_from_its_maker_and_their_planeswalker() {
    let (mut g, bear) = sworn(Seat::P0);
    // A creature that came later promised nothing, and keeps the declaration open.
    let raider = g.put(Seat::P0, "Test Raider");
    let d = g.pass_until(DecisionKind::Attacker);
    g.pick(&d, Opt::attack(bear));
    let d = g.decide();
    assert_eq!(d.kind, DecisionKind::Attacker);
    assert_eq!(g.s.defending_player(bear), Some(Seat::P2));
    g.pick(&d, Opt::attack(raider));
    let offered: Vec<_> = g.decide().candidates.options().collect();
    assert!(offered.contains(&Opt::AttackPlayer(Seat::P1)));
    assert_eq!(offered.len(), 3, "{offered:?}");
}

/// CR 611.2b: the effect ends with the last counter, and another counter doesn't bring it back.
#[test]
fn a_promise_ends_for_good_with_its_counter() {
    let (mut g, bear) = sworn(Seat::P0);
    let at = g.s.current(g.s.object_ref(bear)).unwrap();
    let one = g.s.counters(bear).get(CounterKind::Vow);
    let _ = g.s.remove_counters(at, CounterKind::Vow, one, false);
    while crate::facade::sba::check(&mut g.s, &g.t, &mut g.x.events).unwrap() {}
    g.s.add_counters(at, CounterKind::Vow, one, false).unwrap();
    let offered = aims(&mut g, bear);
    assert!(
        offered.contains(&Opt::AttackPlayer(Seat::P1)),
        "{offered:?}"
    );
    assert_eq!(offered.len(), 3, "{offered:?}");
}

/// "The creature you put a vow counter on will remember its promise if another player gains control
/// of it."
#[test]
fn a_promise_is_kept_under_another_player() {
    let (mut g, bear) = sworn(Seat::P2);
    g.s.board().set_controller(bear, Seat::P2);
    crate::facade::rederive(&mut g.s, &g.t).unwrap();
    g.put(Seat::P2, "Test Raider");
    let d = g.pass_until(DecisionKind::Attacker);
    g.pick(&d, Opt::attack(bear));
    g.decide();
    assert_eq!(g.s.defending_player(bear), Some(Seat::P0));
}

/// Each player put their own counter, whoever controls the effect (CR 122.6a), so each has put one
/// on their own Bear alone.
#[test]
fn each_player_puts_their_own_counter() {
    let (g, bear) = sworn(Seat::P0);
    let put_by =
        |player| Filter::PutCounterOnThisTurn.matches(&g.s, &g.t, bear, player, &Words::NONE);
    assert_eq!(
        [Seat::P0, Seat::P1, Seat::P2].map(put_by),
        [true, false, false]
    );
}

/// Chance picks among the opponents in turn order, and with one opponent it picks nothing.
#[test]
fn damage_to_a_random_opponent_is_dealt_to_the_one_picked() {
    for (seats, picked, lives) in [
        (3, Some(1), vec![20, 17, 20]),
        (3, Some(2), vec![20, 20, 17]),
        (2, None, vec![20, 17]),
    ] {
        let mut g = pod_with(PROMISED, seats, Seat::P0);
        let duelist = g.put(Seat::P0, "Test Duelist");
        let mut chance = Chance::default();
        chance.replay(picked.iter().map(|&result| Random::Number {
            player: Seat::P0,
            min: 1,
            max: 2,
            result,
        }));
        g.x.events.set_chance(Some(chance));
        g.resolve(duelist, &SHOT, None);
        let left: Vec<i64> = (g.s.players().in_seat_order())
            .map(|player| g.s.player(player).life().to_i64())
            .collect();
        assert_eq!(left, lives, "picked {picked:?}");
    }
}
