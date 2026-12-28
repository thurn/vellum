//! What a creature owes or is owed by one opponent and not by another (CR 508.1c, 508.1d): a cost to
//! attack for each of its counters ([`Governed::AttackTaxPerCounter`]) and a requirement to attack
//! an opponent with the most life ([`Governed::AttackHighestLifeOpponent`]).

use super::*;
use crate::facade::reference::verify_all_paths;
use vellum_card::CounterKind;

const fn rule(what: Governed) -> RuleChange {
    RuleChange {
        players: Players::You,
        what,
        when: When::AsUsual,
    }
}

/// "Each creature with one or more counters on it can't attack you or planeswalkers you control
/// unless its controller pays {X}, where X is the number of counters on that creature."
static PER_COUNTER: RuleChange = rule(Governed::AttackTaxPerCounter);
pub(super) static ASSESSOR: CardDef = vellum_card::card(
    "Test Assessor",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&PER_COUNTER)])],
);

/// "This creature attacks an opponent with the most life among your opponents each combat if able."
static AT_THE_TOP: RuleChange = rule(Governed::AttackHighestLifeOpponent);
pub(super) static GLUTTON: CardDef = vellum_card::card(
    "Test Glutton",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .abilities(&[Ability::rule_change(&AT_THE_TOP)])
        .power_toughness(5, 5)],
);

const DECK: &Decklist = &[
    (20, "Test Land"),
    (4, "Test Bear"),
    (2, "Test Raider"),
    (2, "Test Glutton"),
    (2, "Test Assessor"),
    (1, "Test Toll"),
    (1, "Test Goader"),
    (1, "Test Walker"),
    (1, "Test Battle"),
];

fn game(seats: usize) -> Pod {
    pod_with(DECK, seats, Seat::P0)
}

impl Pod {
    fn counters(&mut self, slot: Slot, n: u32) {
        (self.s.board())
            .set_counters(slot, CounterKind::PlusOne, n.into())
            .unwrap();
        crate::facade::rederive(&mut self.s, &self.t).unwrap();
    }

    fn lands(&mut self, n: usize) {
        for _ in 0..n {
            self.put(Seat::P0, "Test Land");
        }
    }

    fn has_life(&mut self, totals: &[(Seat, u32)]) {
        for &(player, life) in totals {
            self.s.board().set_life(player, life.into());
        }
    }

    /// The first attackers P0 is offered, after the reference has checked every declaration that
    /// they lead to.
    fn attackers(&mut self) -> Decision<Large> {
        let d = self.pass_until(DecisionKind::Attacker);
        verify_all_paths(&self.s, &self.t);
        d
    }
}

fn options(d: &Decision<Large>) -> Vec<Opt<Large>> {
    d.candidates.options().collect()
}

/// Of P1 with 20 life and P2 and P3 with 25, either of the last two will do, and nobody else, nor
/// their planeswalker. P0's own 40 life counts for nothing.
#[test]
fn a_tie_leaves_a_choice_among_the_opponents_with_the_most_life() {
    let mut g = game(4);
    let glutton = g.put(Seat::P0, "Test Glutton");
    let other = g.put(Seat::P0, "Test Raider");
    g.enter(Seat::P2, "Test Walker");
    g.has_life(&[
        (Seat::P0, 40),
        (Seat::P1, 20),
        (Seat::P2, 25),
        (Seat::P3, 25),
    ]);
    let d = g.attackers();
    assert_eq!(options(&d), [Opt::attack(glutton), Opt::attack(other)]);
    g.pick(&d, Opt::attack(glutton));
    assert_eq!(
        options(&g.decide()),
        [Opt::AttackPlayer(Seat::P2), Opt::AttackPlayer(Seat::P3)]
    );
}

/// The opponents are those of the player who controls the creature now: under P1's control it must
/// attack P0, who has more life than P2.
#[test]
fn the_opponents_are_those_of_its_controller_now() {
    let mut g = pod_with(DECK, 3, Seat::P1);
    let glutton = g.put(Seat::P0, "Test Glutton");
    g.put(Seat::P1, "Test Raider");
    g.s.board().set_controller(glutton, Seat::P1);
    g.has_life(&[(Seat::P0, 30), (Seat::P1, 50), (Seat::P2, 20)]);
    crate::facade::rederive(&mut g.s, &g.t).unwrap();
    let d = g.attackers();
    assert!(!options(&d).contains(&Opt::Done), "{d:?}");
    g.pick(&d, Opt::attack(glutton));
    g.decide();
    assert_eq!(g.s.defending_player(glutton), Some(Seat::P0));
}

/// CR 508.1d: "that player is not required to pay that cost". P2 alone has the most life and taxes
/// attacks, so the creature need not attack. Once P3 ties with P2, attacking P3 is free.
#[test]
fn a_cost_to_attack_the_opponent_with_the_most_life_need_not_be_paid() {
    for (life, required) in [(20, false), (25, true)] {
        let mut g = game(4);
        let glutton = g.put(Seat::P0, "Test Glutton");
        g.put(Seat::P0, "Test Raider");
        g.put(Seat::P2, "Test Toll");
        g.lands(2);
        g.has_life(&[(Seat::P1, 20), (Seat::P2, 25), (Seat::P3, life)]);
        let d = g.attackers();
        assert_eq!(options(&d).contains(&Opt::Done), !required, "{d:?}");
        g.pick(&d, Opt::attack(glutton));
        let aim = g.decide();
        if required {
            assert_eq!(aim.kind, DecisionKind::Attacker);
            assert_eq!(g.s.defending_player(glutton), Some(Seat::P3));
        } else {
            assert_eq!(options(&aim).len(), 3, "{aim:?}");
        }
    }
}

/// Each attacker owes for its own counters: with three lands, the creature with three of them and
/// the one with one can't both attack, and the one with none always can.
#[test]
fn two_attackers_owe_different_costs() {
    for lands in [3, 4] {
        let mut g = game(2);
        g.put(Seat::P1, "Test Assessor");
        let [one, three, none] = [(); 3].map(|()| g.put(Seat::P0, "Test Bear"));
        let spare = g.put(Seat::P0, "Test Raider");
        g.counters(one, 1);
        g.counters(three, 3);
        g.lands(lands);
        let d = g.attackers();
        assert_eq!(options(&d).len(), 5, "{d:?}");
        g.pick(&d, Opt::attack(three));
        let d = g.pass_until(DecisionKind::Attacker);
        let offered = options(&d);
        assert_eq!(offered.contains(&Opt::attack(one)), lands == 4, "{d:?}");
        assert!(offered.contains(&Opt::attack(none)), "{d:?}");
        assert!(offered.contains(&Opt::attack(spare)), "{d:?}");
        if lands == 4 {
            g.pick(&d, Opt::attack(one));
            let d = g.pass_until(DecisionKind::Attacker);
            g.pick(&d, Opt::Done);
            g.decide();
            let tapped = (g.s.battlefield().iter())
                .filter(|&&slot| {
                    g.s.object(slot).is_tapped() && g.s.definition_name(&g.t, slot) == "Test Land"
                })
                .count();
            assert_eq!(tapped, 4, "three for one creature and one for the other");
        }
    }
}

/// Only the player with the ability, and a planeswalker of theirs, costs anything to attack. A
/// battle they protect and the other opponent are free, so the creature is offered with no land.
#[test]
fn only_the_named_defender_and_their_planeswalkers_are_taxed() {
    for lands in [1, 2] {
        let mut g = game(3);
        g.put(Seat::P1, "Test Assessor");
        let walker = g.enter(Seat::P1, "Test Walker");
        let battle = g.enter(Seat::P1, "Test Battle");
        let bear = g.put(Seat::P0, "Test Bear");
        g.put(Seat::P0, "Test Raider");
        g.counters(bear, 2);
        g.lands(lands);
        let d = g.attackers();
        g.pick(&d, Opt::attack(bear));
        let aim = g.decide();
        let offered = options(&aim);
        for opt in [Opt::AttackPlayer(Seat::P1), Opt::Defender(Some(walker))] {
            assert_eq!(offered.contains(&opt), lands == 2, "{opt:?} in {offered:?}");
        }
        for opt in [Opt::AttackPlayer(Seat::P2), Opt::Defender(Some(battle))] {
            assert!(offered.contains(&opt), "{opt:?} in {offered:?}");
        }
    }
}

/// Two such permanents each ask for the whole cost, one another player has gained asks for that
/// player, and a creature with more counters than any mana pays for stays home.
#[test]
fn the_cost_follows_the_permanents_that_ask_for_it() {
    for (lands, attacks) in [(3, false), (4, true)] {
        let mut g = game(2);
        let first = g.put(Seat::P1, "Test Assessor");
        g.put(Seat::P1, "Test Assessor");
        let bear = g.put(Seat::P0, "Test Bear");
        g.put(Seat::P0, "Test Raider");
        g.counters(bear, 2);
        g.lands(lands);
        let d = g.attackers();
        assert_eq!(options(&d).contains(&Opt::attack(bear)), attacks, "{d:?}");
        g.s.board().set_controller(first, Seat::P0);
        crate::facade::rederive(&mut g.s, &g.t).unwrap();
        let d = g.attackers();
        assert!(options(&d).contains(&Opt::attack(bear)), "{d:?}");
    }
    let mut g = game(2);
    g.put(Seat::P1, "Test Assessor");
    let bear = g.put(Seat::P0, "Test Bear");
    let other = g.put(Seat::P0, "Test Raider");
    g.counters(bear, 300);
    g.lands(4);
    let d = g.pass_until(DecisionKind::Attacker);
    assert_eq!(options(&d), [Opt::Done, Opt::attack(other)]);
}

/// The ruling on Nils: "Your opponents can choose not to pay to attack with a creature with one or
/// more counters on it that attacks 'if able.'" With another player to attack for free, it must.
#[test]
fn a_creature_that_must_attack_need_not_pay_for_its_counters() {
    for (seats, required) in [(2, false), (3, true)] {
        let mut g = game(seats);
        g.put(Seat::P1, "Test Assessor");
        let glutton = g.put(Seat::P0, "Test Glutton");
        g.put(Seat::P0, "Test Raider");
        g.counters(glutton, 1);
        g.lands(1);
        let d = g.attackers();
        assert!(options(&d).contains(&Opt::attack(glutton)), "{d:?}");
        assert_eq!(options(&d).contains(&Opt::Done), !required, "{d:?}");
    }
}

/// Every declaration offered on 300 seeded boards of two to four players is one the reference calls
/// legal, and every legal one is offered.
#[test]
fn seeded_boards_match_the_enumerating_reference() {
    let mut declared = 0;
    for seed in 0..300u64 {
        let mut rng = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(1);
        let mut random = |below: usize| {
            rng ^= rng << 13;
            rng ^= rng >> 7;
            rng ^= rng << 17;
            usize::try_from(rng % below as u64).expect("a small number")
        };
        let seats = 2 + random(3);
        let mut g = game(seats);
        // Shown only when the test fails.
        println!("seed {seed}: {seats} seats");
        for name in ["Test Bear", "Test Bear", "Test Raider", "Test Glutton"] {
            if random(4) > 0 {
                let creature = g.put(Seat::P0, name);
                let counters = u32::try_from(random(4)).expect("a small number");
                println!("seed {seed}: {name} with {counters}");
                g.counters(creature, counters);
            }
        }
        let lands = random(5);
        println!("seed {seed}: {lands} lands");
        g.lands(lands);
        for &player in &Seat::ALL[1..seats] {
            let life = 18 + u32::try_from(random(3)).expect("a small number");
            g.has_life(&[(player, life)]);
            for (name, one_in) in [
                ("Test Assessor", 2),
                ("Test Assessor", 4),
                ("Test Toll", 5),
                ("Test Walker", 4),
            ] {
                if random(one_in) == 0 {
                    println!("seed {seed}: {player:?} at {life} has {name}");
                    g.enter(player, name);
                }
            }
        }
        // The reference follows a declaration from its start, through every pick.
        let mut verified = false;
        for _ in 0..12 {
            let Step::Decide(d) = next(&mut g.s, &g.t, &mut g.x, &mut Replay) else {
                break;
            };
            let pick = match d.kind {
                DecisionKind::Priority => 0,
                DecisionKind::Attacker => {
                    if !verified {
                        verify_all_paths(&g.s, &g.t);
                        verified = true;
                    }
                    declared += 1;
                    random(d.len())
                }
                DecisionKind::AttackTarget => random(d.len()),
                _ => break,
            };
            let pick = u16::try_from(pick).expect("few options");
            apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(pick));
        }
    }
    assert!(declared >= 400, "{declared} declarations");
}
