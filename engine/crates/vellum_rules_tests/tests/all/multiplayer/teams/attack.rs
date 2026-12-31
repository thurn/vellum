//! One attack declared by a team that shares its turns (CR 805.10b): each active player declares their
//! own creatures in seat order, requirements and restrictions are checked over the creatures of the
//! team together, each player pays for their own attackers, and the attack is announced once. The
//! picks offered are checked against the enumerating reference
//! (`crate::facade::reference::verify_all_paths`).

use vellum_card::effect::build::{change_rule, gain_life, you};
use vellum_card::{
    Ability, Amount, CardDef, Cost, CostPart, Duration, Effect, Face, Filter, Governed, ManaCost,
    Objects, Players, RuleChange, Trigger, Types, When,
};
use vellum_kernel::format::Format;
use vellum_module_testing::teams::{ARCHENEMY, THREE_HEADED_GIANT, TWO_HEADED_GIANT};

use super::{Slot, Table};
use crate::LAND;
use crate::facade::ids::Seat;
use crate::facade::reference::verify_all_paths;
use crate::facade::state::{Pending, TurnStep, Zone};
use crate::facade::{CardTable, Decision, DecisionKind, Decklist, Large, Opt};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const P2: Seat = Seat::P2;
const P3: Seat = Seat::P3;

/// A creature with one rule change of its own.
macro_rules! creature {
    ($name:literal, $power:literal / $toughness:literal, $what:expr) => {
        vellum_card::card(
            $name,
            &[Face::EMPTY
                .types(Types::CREATURE)
                .power_toughness($power, $toughness)
                .abilities(&[Ability::rule_change(&RuleChange {
                    players: Players::You,
                    what: $what,
                    when: When::AsUsual,
                })])],
        )
    };
}

/// An enchantment that changes a rule for `$players`.
macro_rules! enchantment {
    ($name:literal, $players:expr, $what:expr) => {
        vellum_card::card(
            $name,
            &[Face::EMPTY
                .types(Types::ENCHANTMENT)
                .abilities(&[Ability::rule_change(&RuleChange {
                    players: $players,
                    what: $what,
                    when: When::AsUsual,
                })])],
        )
    };
}

static BEAR: CardDef = vellum_card::card(
    "Test Bear",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(2, 2)],
);
/// "Whenever this creature attacks, defending player loses 1 life."
static RAIDER: CardDef = vellum_card::card(
    "Test Raider",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(0, 1)
        .abilities(&[
            Ability::triggered(&Trigger::ATTACKS).effect(&Effect::LoseLife {
                player: Players::DefendingPlayer,
                amount: Amount::Fixed(1),
            }),
        ])],
);
/// Mogg Flunkies: "This creature can't attack or block alone."
static FLUNKY: CardDef = creature!(
    "Test Flunky",
    3 / 3,
    Governed::Alone {
        attack: true,
        block: true,
        creatures: Objects::This,
    }
);
/// "This creature attacks each combat if able."
static RAM: CardDef = creature!("Test Ram", 4 / 1, Governed::MustAttack(Objects::This));
/// "This creature can only attack alone."
static HERMIT: CardDef = creature!(
    "Test Hermit",
    1 / 4,
    Governed::OnlyAttacksAlone(Objects::This)
);
/// "This creature can't attack or block unless at least two other creatures attack or block."
static SQUAD: CardDef = creature!(
    "Test Squad",
    2 / 1,
    Governed::UnlessOthers {
        attack: true,
        block: true,
        creatures: Objects::This,
        others: 2,
    }
);
/// "If a creature you control attacks, this creature also attacks if able."
static FOLLOWER: CardDef = creature!(
    "Test Follower",
    3 / 4,
    Governed::AttacksIfOthersAttack(Objects::This)
);
/// "If this creature attacks, all creatures you control attack if able."
static LEADER: CardDef = creature!("Test Leader", 4 / 3, Governed::AllAttackIfThisDoes);
/// "This creature can't attack unless you return an enchantment you control to its owner's hand."
static PAYER: CardDef = creature!(
    "Test Payer",
    2 / 3,
    Governed::AttackCostPart {
        creatures: Objects::This,
        cost: &const { CostPart::return_to_hand(Filter::Types(Types::ENCHANTMENT)) },
    }
);

/// Silent Arbiter's "No more than one creature can attack each combat."
static ARBITER: CardDef = enchantment!(
    "Test Arbiter",
    Players::EachPlayer,
    Governed::CombatLimit {
        attackers: Some(1),
        blockers: None,
    }
);
/// "No more than two creatures can attack each combat."
static NARROWS: CardDef = enchantment!(
    "Test Narrows",
    Players::EachPlayer,
    Governed::CombatLimit {
        attackers: Some(2),
        blockers: None,
    }
);
/// Propaganda: "Creatures can't attack you unless their controller pays {2} for each creature they
/// control that's attacking you."
static TOLL: CardDef = enchantment!(
    "Test Toll",
    Players::You,
    Governed::AttackCost(ManaCost::generic(2))
);
/// "No more than one creature can attack you each combat."
static GATE: CardDef = enchantment!(
    "Test Gate",
    Players::EachPlayer,
    Governed::AttackLimitAgainst(Players::You, 1)
);
/// "Each opponent must attack you or a planeswalker you control with at least one creature each
/// combat if able."
static TROVE: CardDef = enchantment!(
    "Test Trove",
    Players::EachOpponent,
    Governed::MustAttackYouOrPlaneswalkers
);
/// "Each opponent must attack with at least one creature each combat if able."
static MUSTER: CardDef = enchantment!(
    "Test Muster",
    Players::EachOpponent,
    Governed::AtLeastOneAttacker
);
/// "If a creature an opponent controls attacks, all creatures that opponent controls attack if able."
static CURFEW: CardDef = enchantment!(
    "Test Curfew",
    Players::EachOpponent,
    Governed::AllAttackIfAnyDoes
);

/// "{0}: You choose which creatures attack this turn."
static CHOOSES: Effect = change_rule(
    &RuleChange {
        players: Players::EachPlayer,
        what: Governed::ChooseAttackers(Players::You),
        when: When::AsUsual,
    },
    Duration::EndOfTurn,
);
static WARLORD: CardDef = vellum_card::card(
    "Test Warlord",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::NONE)
            .effect(&CHOOSES)
            .once_each_turn()])],
);

/// "{0}: You gain 1 life." Whoever controls it is always asked for priority, because they have
/// something to do with it.
static FONT: CardDef = vellum_card::card(
    "Test Font",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::NONE).effect(&gain_life(you(), 1))])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &BEAR, &RAIDER, &FLUNKY, &RAM, &HERMIT, &SQUAD, &FOLLOWER, &LEADER, &PAYER, &ARBITER,
    &NARROWS, &TOLL, &GATE, &TROVE, &MUSTER, &CURFEW, &FONT, &WARLORD,
]);

/// Everything but the costs that aren't mana, which leave out the count of the places to attack.
const DECK: &Decklist = &[
    (20, "Test Land"),
    (6, "Test Bear"),
    (2, "Test Raider"),
    (2, "Test Flunky"),
    (3, "Test Ram"),
    (2, "Test Hermit"),
    (2, "Test Squad"),
    (2, "Test Follower"),
    (2, "Test Leader"),
    (2, "Test Arbiter"),
    (2, "Test Narrows"),
    (2, "Test Toll"),
    (2, "Test Gate"),
    (2, "Test Trove"),
    (2, "Test Muster"),
    (2, "Test Curfew"),
    (1, "Test Warlord"),
    (1, "Test Font"),
];

/// Costs of both kinds, and no limit on the attackers of one player.
const COSTLY: &Decklist = &[
    (20, "Test Land"),
    (6, "Test Bear"),
    (3, "Test Flunky"),
    (3, "Test Ram"),
    (3, "Test Squad"),
    (3, "Test Payer"),
    (3, "Test Hermit"),
    (6, "Test Toll"),
    (4, "Test Muster"),
    (2, "Test Narrows"),
    (2, "Test Curfew"),
    (1, "Test Font"),
];

/// P0 and P1's third turn, with `creatures` on the battlefield for each of them.
fn deal_with(
    format: Format,
    seats: usize,
    deck: &Decklist,
    creatures: &[(Seat, &str)],
) -> (Table, Vec<Slot>) {
    let mut g = super::deal(format, seats, &CARDS, deck, (5, P0));
    for &player in &Seat::ALL[..seats] {
        g.put(player, "Test Font", Zone::Battlefield);
    }
    let slots = (creatures.iter())
        .map(|&(player, name)| g.put(player, name, Zone::Battlefield))
        .collect();
    (g, slots)
}

fn deal(creatures: &[(Seat, &str)]) -> (Table, Vec<Slot>) {
    deal_with(TWO_HEADED_GIANT, 4, DECK, creatures)
}

impl Table {
    /// The first question of the declaration of attackers.
    fn attackers(&mut self) -> Decision<Large> {
        self.play_until(|_, d| d.kind == DecisionKind::Attacker)
    }

    /// Declares `creature` as an attacker of `player`.
    fn attack(&mut self, creature: Slot, player: Seat) {
        let d = self.decide();
        assert_eq!(d.kind, DecisionKind::Attacker);
        self.pick(&d, |opt| opt == Opt::attack(creature));
        let aim = self.decide();
        self.pick(&aim, |opt| opt == Opt::AttackPlayer(player));
    }

    fn done(&mut self) {
        let d = self.decide();
        self.pick(&d, |opt| opt == Opt::Done);
    }

    fn attacks(&self, slot: Slot) -> Option<Seat> {
        self.s.defending_player(slot)
    }
}

/// Who declares attackers in `d`, and what they may do.
fn asked(d: &Decision<Large>) -> (DecisionKind, Seat, Vec<Opt<Large>>) {
    (d.kind, d.player, d.candidates.options().collect())
}

fn offer(player: Seat, options: &[Opt<Large>]) -> (DecisionKind, Seat, Vec<Opt<Large>>) {
    (DecisionKind::Attacker, player, options.to_vec())
}

/// Each teammate declares for their own creatures, each creature attacks the opponent chosen for it,
/// and nothing taps or triggers until the second of them is done.
#[test]
fn teammates_attack_different_players_in_one_declaration() {
    let (mut g, slots) = deal(&[(P0, "Test Raider"), (P1, "Test Raider"), (P1, "Test Bear")]);
    let [mine, theirs, bear] = slots[..] else {
        unreachable!("three creatures");
    };
    let d = g.attackers();
    assert_eq!(asked(&d), offer(P0, &[Opt::Done, Opt::attack(mine)]));
    verify_all_paths(&g.s, &g.t);
    g.attack(mine, P2);
    g.play_until(|_, d| d.player == P1);
    assert!(!g.is_tapped(mine) && g.s.stack().is_empty());
    g.attack(theirs, P3);
    g.done();
    assert_eq!((g.attacks(mine), g.attacks(theirs)), (Some(P2), Some(P3)));
    assert!(g.is_tapped(mine) && g.is_tapped(theirs) && !g.is_tapped(bear));
    let d = g.play_until(|_, d| d.kind == DecisionKind::Priority);
    assert_eq!(d.player, P0);
    assert_eq!(g.s.stack().len(), 2);
}

/// A player with no creature to attack with is passed over.
#[test]
fn a_teammate_with_nothing_to_attack_with_is_not_asked() {
    let (mut g, slots) = deal(&[(P1, "Test Bear")]);
    let d = g.attackers();
    assert_eq!(asked(&d), offer(P1, &[Opt::Done, Opt::attack(slots[0])]));
}

/// "Can't attack alone" counts a teammate's creature. Its controller may finish because the teammate
/// can still join, and then the teammate has to.
#[test]
fn a_creature_that_cant_attack_alone_attacks_with_a_teammates() {
    let (mut g, slots) = deal(&[(P0, "Test Flunky"), (P1, "Test Bear")]);
    g.attackers();
    verify_all_paths(&g.s, &g.t);
    g.attack(slots[0], P2);
    let d = g.decide();
    // The teammate's bear has to attack, so the only question left is whom.
    assert_eq!((d.kind, d.player), (DecisionKind::AttackTarget, P1));
    g.pick(&d, |opt| opt == Opt::AttackPlayer(P3));
    assert_eq!(
        (g.attacks(slots[0]), g.attacks(slots[1])),
        (Some(P2), Some(P3))
    );
}

/// Declared second, the same creature needs one that attacks already. Without one it can't attack.
#[test]
fn a_creature_that_cant_attack_alone_stays_home_alone() {
    for joins in [true, false] {
        let (mut g, slots) = deal(&[(P0, "Test Bear"), (P1, "Test Flunky")]);
        g.attackers();
        if joins {
            g.attack(slots[0], P2);
            let d = g.decide();
            assert_eq!(asked(&d), offer(P1, &[Opt::Done, Opt::attack(slots[1])]));
        } else {
            g.done();
            g.play_until(|_, d| d.kind != DecisionKind::Attacker);
        }
        assert!(!g.s.object(slots[1]).is_attacking());
    }
}

/// While no other attacker is possible, the controller of a creature that can't attack alone isn't
/// offered it, or can't finish once it is declared.
#[test]
fn nobody_finishes_with_a_creature_that_needs_company() {
    let (mut g, slots) = deal(&[(P0, "Test Flunky"), (P0, "Test Bear"), (P0, "Test Ram")]);
    g.attackers();
    verify_all_paths(&g.s, &g.t);
    g.attack(slots[2], P2);
    g.attack(slots[0], P2);
    assert!(g.decide().candidates.options().any(|opt| opt == Opt::Done));

    let (mut g, slots) = deal(&[(P0, "Test Flunky"), (P0, "Test Bear"), (P0, "Test Bear")]);
    g.attackers();
    g.attack(slots[0], P2);
    let d = g.decide();
    assert_eq!(d.player, P0);
    assert!((d.candidates.options()).all(|opt| opt != Opt::Done));
}

/// "No more than one creature can attack each combat." is about the team's attack.
#[test]
fn a_limit_on_attackers_is_the_teams() {
    for first in [true, false] {
        let (mut g, slots) = deal(&[(P0, "Test Bear"), (P1, "Test Bear"), (P2, "Test Arbiter")]);
        g.attackers();
        verify_all_paths(&g.s, &g.t);
        if first {
            g.attack(slots[0], P2);
        } else {
            g.done();
            g.attack(slots[1], P3);
        }
        g.play_until(|_, d| d.kind != DecisionKind::Attacker);
        let attacking = [slots[0], slots[1]].map(|slot| g.s.object(slot).is_attacking());
        assert_eq!(attacking, [first, !first]);
    }
}

/// A creature that must attack keeps its own controller from finishing, not their teammate. With room
/// for one attacker, either teammate's may be the one.
#[test]
fn a_creature_that_must_attack_binds_its_controller() {
    let (mut g, slots) = deal(&[(P0, "Test Bear"), (P1, "Test Ram"), (P1, "Test Bear")]);
    let d = g.attackers();
    verify_all_paths(&g.s, &g.t);
    assert_eq!(asked(&d), offer(P0, &[Opt::Done, Opt::attack(slots[0])]));
    g.pick(&d, |opt| opt == Opt::Done);
    let d = g.decide();
    let (kind, player, options) = asked(&d);
    assert_eq!(
        (kind, player, options.len()),
        (DecisionKind::Attacker, P1, 2)
    );
    assert!((slots[1..3].iter()).all(|&slot| options.contains(&Opt::attack(slot))));

    let rams = [(P0, "Test Ram"), (P1, "Test Ram"), (P0, "Test Bear")];
    let (mut g, slots) = deal(&[&rams[..], &[(P2, "Test Arbiter")]].concat());
    let d = g.attackers();
    verify_all_paths(&g.s, &g.t);
    assert_eq!(asked(&d), offer(P0, &[Opt::Done, Opt::attack(slots[0])]));
    g.pick(&d, |opt| opt == Opt::Done);
    g.play_until(|_, d| d.kind != DecisionKind::Attacker && d.kind != DecisionKind::AttackTarget);
    assert!(g.s.object(slots[1]).is_attacking());
}

/// Each player pays {2} for each of their own creatures from their own lands, in seat order, once both
/// have declared.
#[test]
fn each_player_pays_for_their_own_attackers() {
    let land = |player| [(player, "Test Land"); 2];
    let creatures = [
        (P0, "Test Bear"),
        (P0, "Test Ram"),
        (P1, "Test Bear"),
        (P2, "Test Toll"),
    ];
    let (mut g, slots) = deal(&[&creatures[..], &land(P0), &land(P1)].concat());
    g.attackers();
    verify_all_paths(&g.s, &g.t);
    let tapped =
        |g: &Table, lands: &[Slot]| lands.iter().filter(|&&land| g.is_tapped(land)).count();
    let (of_p0, of_p1) = (&slots[4..6], &slots[6..8]);
    g.attack(slots[0], P2);
    // P0 can pay for one creature. The ram attacks P3 for free, whom it isn't asked about.
    g.play_until(|_, d| d.player == P1);
    assert_eq!((g.attacks(slots[1]), tapped(&g, of_p0)), (Some(P3), 0));
    g.attack(slots[2], P2);
    g.play_until(|_, d| d.kind == DecisionKind::Priority);
    assert_eq!((tapped(&g, of_p0), tapped(&g, of_p1)), (2, 2));

    // P1 can't pay with P0's lands.
    let (mut g, slots) = deal(&[&creatures[..], &land(P0), &land(P0)].concat());
    g.attackers();
    g.play_until(|_, d| d.player == P1);
    let d = g.decide();
    g.pick(&d, |opt| opt == Opt::attack(slots[2]));
    let d = g.play_until(|_, d| d.kind != DecisionKind::AttackTarget || d.player != P1);
    assert_ne!(d.kind, DecisionKind::AttackTarget);
    assert_eq!(g.attacks(slots[2]), Some(P3));
}

/// Costs that aren't mana are paid by each player with their own permanents.
#[test]
fn each_player_pays_with_their_own_permanents() {
    let board = [
        (P0, "Test Payer"),
        (P1, "Test Payer"),
        (P0, "Test Muster"),
        (P0, "Test Curfew"),
        (P1, "Test Muster"),
    ];
    let (mut g, slots) = deal_with(TWO_HEADED_GIANT, 4, COSTLY, &board);
    g.attackers();
    verify_all_paths(&g.s, &g.t);
    g.attack(slots[0], P2);
    g.attack(slots[1], P2);
    let d = g.decide();
    assert_eq!((d.kind, d.player), (DecisionKind::ChooseObject, P0));
    assert!(matches!(g.s.pending(), Pending::PayingPartsToAttack { .. }));
    g.play_until(|_, d| d.kind == DecisionKind::Priority);
    let at_home = |slot: Slot| g.s.object(slot).zone() == Zone::Battlefield;
    assert!(at_home(slots[2]) != at_home(slots[3]) && !at_home(slots[4]));
    assert!(
        slots[..2]
            .iter()
            .all(|&slot| g.s.object(slot).is_attacking())
    );
}

/// "All creatures that opponent controls attack if able." asks nothing of a teammate's creatures.
#[test]
fn a_teammates_attack_sets_off_nothing_of_ones_own() {
    let board = [
        (P0, "Test Bear"),
        (P0, "Test Raider"),
        (P1, "Test Bear"),
        (P1, "Test Raider"),
        (P2, "Test Curfew"),
    ];
    let (mut g, slots) = deal(&board);
    g.attackers();
    verify_all_paths(&g.s, &g.t);
    g.attack(slots[0], P2);
    let d = g.play_until(|_, d| d.player == P1);
    assert!(g.s.object(slots[1]).is_attacking());
    assert_eq!(asked(&d).2[0], Opt::Done);
    g.attack(slots[2], P2);
    g.play_until(|_, d| d.kind == DecisionKind::Priority);
    assert!(g.s.object(slots[3]).is_attacking());
}

/// The teammate who declares goes on once the one before them, or they themself, has left.
#[test]
fn the_attack_goes_on_when_a_teammate_leaves() {
    // P0 is the archenemy. P1, P2 and P3 share a turn and have totals of their own.
    let deal = || {
        let board = [(P1, "Test Bear"), (P2, "Test Bear"), (P3, "Test Bear")];
        let mut g = super::deal(ARCHENEMY, 4, &CARDS, DECK, (4, P1));
        let slots = board.map(|(player, name)| g.put(player, name, Zone::Battlefield));
        for player in [P0, P1, P2, P3] {
            g.put(player, "Test Font", Zone::Battlefield);
        }
        g.attackers();
        (g, slots)
    };
    let choose = |g: &mut Table, slot| {
        let d = g.decide();
        g.pick(&d, |opt| opt == Opt::attack(slot));
    };
    let (mut g, slots) = deal();
    choose(&mut g, slots[0]);
    assert_eq!(g.decide().player, P2);
    g.concede(P2);
    let d = g.decide();
    assert_eq!(asked(&d), offer(P3, &[Opt::Done, Opt::attack(slots[2])]));
    choose(&mut g, slots[2]);
    g.play_until(|_, d| d.kind == DecisionKind::Priority);
    assert_eq!(
        (g.attacks(slots[0]), g.attacks(slots[2])),
        (Some(P0), Some(P0))
    );
    assert!(g.is_tapped(slots[0]));

    // The last to declare leaves.
    let (mut g, slots) = deal();
    choose(&mut g, slots[0]);
    g.done();
    assert_eq!(g.decide().player, P3);
    g.concede(P3);
    g.play_until(|_, d| d.kind == DecisionKind::Priority);
    assert!(g.is_tapped(slots[0]) && g.s.object(slots[0]).is_attacking());

    // The first leaves with their attacker while another declares.
    let (mut g, slots) = deal();
    choose(&mut g, slots[0]);
    g.concede(P1);
    let d = g.decide();
    assert_eq!(asked(&d), offer(P2, &[Opt::Done, Opt::attack(slots[1])]));
}

/// Another player chooses the attackers of each teammate. Each is asked whether they pay for their own
/// as soon as those are chosen, and a refusal takes back only theirs.
#[test]
fn a_teammate_refuses_to_pay_for_their_own_attackers_alone() {
    let lands = [P0, P0, P1, P1].map(|player| (player, "Test Land"));
    let board = [
        (P0, "Test Bear"),
        (P1, "Test Bear"),
        (P2, "Test Toll"),
        (P3, "Test Toll"),
        (P2, "Test Warlord"),
    ];
    let (mut g, slots) = deal(&[&board[..], &lands].concat());
    let d = g.play_until(|_, d| {
        d.player == P2 && (d.candidates.options()).any(|opt| matches!(opt, Opt::Activate { .. }))
    });
    g.pick(&d, |opt| matches!(opt, Opt::Activate { .. }));
    let d = g.attackers();
    assert_eq!((d.player, d.decider), (P0, P2));
    for (at, player) in [(0, P0), (1, P1)] {
        let d = g.play_until(|_, d| d.kind == DecisionKind::Attacker && d.player == player);
        g.pick(&d, |opt| opt == Opt::attack(slots[at]));
        let d = g.play_until(|_, d| d.kind == DecisionKind::YesNo);
        assert_eq!((d.player, d.decider), (player, player));
        assert!(matches!(g.s.pending(), Pending::AgreeToAttack { .. }));
        g.pick(&d, |opt| {
            opt == if player == P0 { Opt::Yes } else { Opt::No }
        });
    }
    g.play_until(|_, d| d.kind == DecisionKind::Priority);
    let attacking = [slots[0], slots[1]].map(|slot| g.s.object(slot).is_attacking());
    assert_eq!(attacking, [true, false]);
    let tapped = |lands: &[Slot]| lands.iter().filter(|&&land| g.is_tapped(land)).count();
    assert_eq!((tapped(&slots[5..7]), tapped(&slots[7..])), (2, 0));
}

/// Two creatures that each cost an enchantment to attack with are no company for a third while there is
/// one enchantment: it needs two others. The archenemy is a team of one.
#[test]
fn company_that_cant_all_be_paid_for_is_no_company() {
    for enchantments in [1, 2] {
        let mut g = super::deal(ARCHENEMY, 4, &CARDS, COSTLY, (5, P0));
        g.put(P0, "Test Font", Zone::Battlefield);
        let squad = g.put(P0, "Test Squad", Zone::Battlefield);
        for name in ["Test Payer", "Test Payer"] {
            g.put(P0, name, Zone::Battlefield);
        }
        for name in &["Test Muster", "Test Curfew"][..enchantments] {
            g.put(P0, name, Zone::Battlefield);
        }
        let d = g.attackers();
        verify_all_paths(&g.s, &g.t);
        let offered = (d.candidates.options()).any(|opt| opt == Opt::attack(squad));
        assert_eq!(offered, enchantments == 2);
    }
}

/// Every declaration of many boards of one team, each with creatures of every player on it.
fn seeded(format: Format, seats: usize, deck: &Decklist, names: [&[&str]; 2], least: u32) {
    let (mut boards, team) = (0, seats / 2);
    let [creatures, enchantments] = names;
    for seed in 0..150u32 {
        let mut bits = (seed + 1).wrapping_mul(0x9e37_79b9) ^ 0x5bd1_e995;
        let mut roll = |n: usize| {
            bits ^= bits << 13;
            bits ^= bits >> 17;
            bits ^= bits << 5;
            bits as usize % n
        };
        let mut g = super::deal(format, seats, &CARDS, deck, (5, P0));
        let seat = |index: usize| Seat::ALL[index];
        let mut board = Vec::new();
        for at in 0..3 + roll(2) {
            let name = if roll(3) == 0 {
                "Test Bear"
            } else {
                creatures[roll(creatures.len())]
            };
            let player = if at < team { at } else { roll(team) };
            board.push((seat(player), name));
        }
        for _ in 0..roll(3) + usize::from(!creatures.contains(&"Test Payer")) {
            let name = enchantments[roll(enchantments.len())];
            board.push((seat(team + roll(seats - team)), name));
        }
        for _ in 0..roll(7) {
            board.push((seat(roll(team)), "Test Land"));
        }
        if creatures.contains(&"Test Payer") && roll(2) == 0 {
            board.push((seat(roll(team)), "Test Muster"));
        }
        let mut dealt = std::collections::BTreeMap::new();
        board.retain(|&(player, name)| {
            let so_far = dealt.entry((player.index(), name)).or_insert(0u8);
            *so_far += 1;
            deck.iter()
                .any(|&(copies, card)| card == name && *so_far <= copies)
        });
        let slots: Vec<Slot> = (board.iter())
            .map(|&(player, name)| g.put(player, name, Zone::Battlefield))
            .collect();
        let d = g.play_until(|s, d| {
            d.kind == DecisionKind::Attacker || s.turn().step() > TurnStep::DeclareAttackers
        });
        let declared = slots.iter().any(|&slot| g.s.object(slot).is_attacking());
        // A part that has one legal answer is declared unasked.
        let begun =
            matches!(g.s.pending(), Pending::DeclareAttackers { done, .. } if !done.is_empty());
        if d.kind == DecisionKind::Attacker && !declared && !begun {
            // Names the board in the output of a failure.
            println!("board {seed}: {board:?}");
            verify_all_paths(&g.s, &g.t);
            boards += 1;
        }
    }
    assert!(boards >= least, "only {boards} boards ask for attackers");
}

const RESTRICTED: &[&str] = &[
    "Test Raider",
    "Test Flunky",
    "Test Ram",
    "Test Hermit",
    "Test Squad",
    "Test Follower",
    "Test Leader",
];
const RULES: &[&str] = &[
    "Test Arbiter",
    "Test Narrows",
    "Test Trove",
    "Test Muster",
    "Test Curfew",
];

#[test]
fn seeded_team_boards_agree_with_the_reference() {
    seeded(TWO_HEADED_GIANT, 4, DECK, [RESTRICTED, RULES], 70);
}

#[test]
fn seeded_boards_of_three_teammates_agree_with_the_reference() {
    seeded(THREE_HEADED_GIANT, 6, DECK, [RESTRICTED, RULES], 70);
}

#[test]
fn seeded_team_boards_with_few_places_to_attack_agree_with_the_reference() {
    let rules = &[
        "Test Gate",
        "Test Gate",
        "Test Trove",
        "Test Muster",
        "Test Curfew",
    ];
    seeded(TWO_HEADED_GIANT, 4, DECK, [RESTRICTED, rules], 70);
}

#[test]
fn seeded_team_boards_with_costs_agree_with_the_reference() {
    let creatures = &[
        "Test Payer",
        "Test Payer",
        "Test Flunky",
        "Test Ram",
        "Test Squad",
        "Test Hermit",
    ];
    let rules = &["Test Toll", "Test Toll", "Test Narrows"];
    seeded(TWO_HEADED_GIANT, 4, COSTLY, [creatures, rules], 70);
}
