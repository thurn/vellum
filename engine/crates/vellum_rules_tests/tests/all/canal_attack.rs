//! "Whenever this creature and another creature attack different players, this creature can't be
//! blocked this combat": both must attack players, so a planeswalker's attacker does not count
//! (see CR 508.3a), and with one opponent the players never differ.

use vellum_card::effect::build::{change_rule, this};
use vellum_card::{Duration, Governed, Players, RuleChange, Subject, Trigger, When};

use super::chosen_hand_size::Table;
use crate::LAND;
use crate::facade::card::{Ability, CardDef, Face, Objects, Types};
use crate::facade::filter::Filter;
use crate::facade::ids::Seat;
use crate::facade::state::CounterKind;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Large, Opt, PlayerSet, Profile};

type Slot = <Large as crate::facade::Layout>::Slot;

static ATTACKS_APART: Trigger = Trigger::attacks_with_other(
    Subject::This,
    &Filter::AttackingAnotherPlayerThan(&Objects::This),
    Players::You,
);
static CANT_BE_BLOCKED: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::BeBlocked(this()),
    when: When::AsUsual,
};
static COURIER: CardDef = vellum_card::card(
    "Test Courier",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .abilities(&[Ability::triggered(&ATTACKS_APART)
            .effect(&change_rule(&CANT_BE_BLOCKED, Duration::EndOfCombat))])
        .power_toughness(3, 5)],
);
static BEAR: CardDef = vellum_card::card(
    "Test Bear",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(2, 2)],
);
static WALKER: CardDef = vellum_card::card(
    "Test Walker",
    &[Face {
        types: Types::PLANESWALKER,
        loyalty: Some(5),
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&COURIER, &BEAR, &WALKER, &LAND]);
const DECK: &Decklist = &[
    (4, "Test Courier"),
    (8, "Test Bear"),
    (4, "Test Walker"),
    (24, "Test Land"),
];

/// Declares each creature attacking as the option beside it says. A game with one defending
/// player and no planeswalker asks nothing about whom.
fn attack(g: &mut Table, attacks: &[(Slot, Opt<Large>)]) {
    for &(creature, aim) in attacks {
        let d = g.pass_until(DecisionKind::Attacker);
        g.pick(&d, Opt::attack(creature));
        let next = g.decide();
        if next.kind == DecisionKind::AttackTarget {
            g.pick(&next, aim);
        }
    }
    let d = g.decide();
    if d.kind == DecisionKind::Attacker {
        g.pick(&d, Opt::Done);
    }
}

/// How many triggered abilities wait on the stack once attackers are declared.
fn triggers(g: &mut Table) -> usize {
    assert_eq!(g.decide().kind, DecisionKind::Priority);
    g.s.stack().len()
}

/// A game of `seats` players with a courier and two bears of P0's. P0 has full control, so
/// the game stops while the courier's trigger is on the stack and [`triggers`] can count it.
fn game(seats: usize) -> (Table, Slot, [Slot; 2]) {
    let mut g = Table::new(&CARDS, DECK, seats);
    g.s.set_profile(Profile {
        full_control: PlayerSet::only(Seat::P0),
        ..Profile::EXACT
    });
    let courier = g.put(Seat::P0, "Test Courier");
    let bears = [(); 2].map(|()| g.put(Seat::P0, "Test Bear"));
    (g, courier, bears)
}

#[test]
fn split_attacks_trigger_once() {
    let (mut g, courier, [first, second]) = game(3);
    // A creature left at home, so that the attack is declared by saying it is done.
    g.put(Seat::P0, "Test Bear");
    attack(
        &mut g,
        &[
            (courier, Opt::AttackPlayer(Seat::P1)),
            (first, Opt::AttackPlayer(Seat::P2)),
            (second, Opt::AttackPlayer(Seat::P2)),
        ],
    );
    assert_eq!(triggers(&mut g), 1);
}

#[test]
fn attackers_of_one_player_or_of_a_planeswalker_do_not_count() {
    let (mut g, courier, [first, second]) = game(3);
    let walker = g.put(Seat::P2, "Test Walker");
    (g.s.board().set_counters(walker, CounterKind::Loyalty, 5)).unwrap();
    g.rederive();
    attack(
        &mut g,
        &[
            (courier, Opt::AttackPlayer(Seat::P1)),
            (first, Opt::AttackPlayer(Seat::P1)),
            (second, Opt::Defender(Some(walker))),
        ],
    );
    assert_eq!(triggers(&mut g), 0);

    // Nor does the courier attack a player when it attacks the planeswalker.
    let (mut g, courier, [first, _]) = game(3);
    let walker = g.put(Seat::P2, "Test Walker");
    (g.s.board().set_counters(walker, CounterKind::Loyalty, 5)).unwrap();
    g.rederive();
    attack(
        &mut g,
        &[
            (courier, Opt::Defender(Some(walker))),
            (first, Opt::AttackPlayer(Seat::P1)),
        ],
    );
    assert_eq!(triggers(&mut g), 0);
}

#[test]
fn two_players_never_trigger() {
    let (mut g, courier, [first, _]) = game(2);
    let aim = Opt::AttackPlayer(Seat::P1);
    attack(&mut g, &[(courier, aim), (first, aim)]);
    assert_eq!(triggers(&mut g), 0);
}

#[test]
fn the_courier_cannot_be_blocked_only_after_a_split_attack() {
    for split in [true, false] {
        let (mut g, courier, [first, _]) = game(3);
        let guard = g.put(Seat::P1, "Test Bear");
        let other = if split { Seat::P2 } else { Seat::P1 };
        attack(
            &mut g,
            &[
                (courier, Opt::AttackPlayer(Seat::P1)),
                (first, Opt::AttackPlayer(other)),
            ],
        );
        let life = g.s.player(Seat::P1).life();
        let mut offered = false;
        // Until combat damage, declining every block.
        while g.s.player(Seat::P1).life() == life {
            let d = g.decide();
            if d.kind == DecisionKind::Blocker {
                offered |= (0..d.len() as u16)
                    .any(|i| d.candidates.option(Choice(i)) == Some(Opt::Block(guard)));
                g.pick(&d, Opt::Done);
            } else {
                assert_eq!(d.kind, DecisionKind::Priority, "{d:?}");
                g.pick(&d, Opt::Pass);
            }
        }
        assert_eq!(offered, !split, "split: {split}");
    }
}
