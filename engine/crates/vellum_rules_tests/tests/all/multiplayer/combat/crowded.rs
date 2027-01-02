//! "No more than one creature can attack you each combat." (CR 508.1c), in a game with other things
//! to attack: which creature takes the one place decides what the others can still obey (CR
//! 508.1d). The attack picks are checked against the enumerating reference on every path in each game
//! here.

use super::*;
use crate::facade::reference::verify_all_paths;

/// "No more than one creature can attack you each combat."
pub(super) static GATE: CardDef = vellum_card::card(
    "Test Gate",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::AttackLimitAgainst(Players::You, 1),
            when: When::AsUsual,
        })])],
);

/// "Target creature attacks you this turn if able."
static ATTACKS_YOU: Effect = change_rule(
    &RuleChange {
        players: Players::You,
        what: Governed::AttacksPlayerIfAble(Objects::Target(SpecIx::new(0))),
        when: When::AsUsual,
    },
    Duration::EndOfTurn,
);
static LURES: Ability = Ability::activated(Cost::NONE)
    .targeting(&ANY_CREATURE)
    .effect(&ATTACKS_YOU);
pub(super) static SIREN: CardDef = vellum_card::card(
    "Test Siren",
    &[Face::EMPTY.types(Types::ARTIFACT).abilities(&[LURES])],
);

/// "This creature can't attack alone.", and "This creature can only attack alone."
pub(super) static FLUNKY: CardDef = vellum_card::card(
    "Test Flunky",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Alone {
                attack: true,
                block: false,
                creatures: Objects::This,
            },
            when: When::AsUsual,
        })])
        .power_toughness(3, 3)],
);
pub(super) static HERMIT: CardDef = vellum_card::card(
    "Test Hermit",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::OnlyAttacksAlone(Objects::This),
            when: When::AsUsual,
        })])
        .power_toughness(1, 4)],
);
/// "This creature can't attack unless a creature with greater power also attacks."
pub(super) static SHY: CardDef = vellum_card::card(
    "Test Shy",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UnlessGreaterPower {
                attack: true,
                block: false,
                creatures: Objects::This,
            },
            when: When::AsUsual,
        })])
        .power_toughness(1, 1)],
);

const GATED_DECK: &Decklist = &[
    (20, "Test Land"),
    (4, "Test Bear"),
    (2, "Test Raider"),
    (2, "Test Gate"),
    (2, "Test Siren"),
    (2, "Test Walker"),
    (2, "Test Trove"),
    (1, "Test Goader"),
    (1, "Test Hedge"),
    (1, "Test Refuge"),
    (1, "Test Narrows"),
    (1, "Test Curfew"),
    (1, "Test Toll"),
    (1, "Test Bander"),
    (1, "Test Exile"),
    (1, "Test Flunky"),
    (1, "Test Hermit"),
    (1, "Test Shy"),
    (2, "Test Squad"),
    (1, "Test Follower"),
];

const P1: Opt<Large> = Opt::AttackPlayer(Seat::P1);
const P2: Opt<Large> = Opt::AttackPlayer(Seat::P2);

fn gated(seats: usize) -> Pod {
    pod_with(GATED_DECK, seats, Seat::P0)
}

fn options(d: &Decision<Large>) -> Vec<Opt<Large>> {
    d.candidates.options().collect()
}

/// The attackers P0 is offered, after the reference has checked every declaration.
fn attackers(g: &mut Pod) -> Decision<Large> {
    let d = g.pass_until(DecisionKind::Attacker);
    verify_all_paths(&g.s, &g.t);
    d
}

/// Once one creature attacks P1, the other may attack only P2. P1's planeswalker has no such limit.
#[test]
fn a_second_creature_attacks_someone_else() {
    let mut g = gated(3);
    let [bear, raider] = ["Test Bear", "Test Raider"].map(|name| g.put(Seat::P0, name));
    g.put(Seat::P1, "Test Gate");
    let walker = g.enter(Seat::P1, "Test Walker");
    let d = attackers(&mut g);
    g.pick(&d, Opt::attack(bear));
    let aim = g.decide();
    let at_walker = Opt::Defender(Some(walker));
    assert_eq!(options(&aim), [P1, P2, at_walker]);
    g.pick(&aim, P1);
    let d = g.decide();
    assert_eq!(options(&d), [Opt::Done, Opt::attack(raider)]);
    g.pick(&d, Opt::attack(raider));
    let aim = g.decide();
    assert_eq!(options(&aim), [P2, at_walker]);
}

/// With one opponent and nothing else to attack, the declaration ends with one attacker, though both
/// creatures must attack if able.
#[test]
fn one_creature_attacks_the_only_opponent() {
    let mut g = gated(2);
    let creatures = ["Test Bear", "Test Raider"].map(|name| g.put(Seat::P0, name));
    g.put(Seat::P1, "Test Gate");
    let siren = g.put(Seat::P1, "Test Siren");
    for creature in creatures {
        g.resolve(siren, &LURES, Some(creature));
    }
    let d = attackers(&mut g);
    assert_eq!(options(&d), creatures.map(Opt::attack));
    g.pick(&d, Opt::attack(creatures[1]));
    let d = g.decide();
    assert_ne!(d.kind, DecisionKind::Attacker);
    assert!(g.s.object(creatures[1]).is_attacking());
    assert!(!g.s.object(creatures[0]).is_attacking());
}

/// The raider obeys two requirements by attacking P1 and the bear one, so the raider takes the one
/// place. The bear may still attack P2, or stay home.
#[test]
fn the_creature_that_obeys_more_takes_the_place() {
    let mut g = gated(3);
    let [bear, raider] = ["Test Bear", "Test Raider"].map(|name| g.put(Seat::P0, name));
    g.put(Seat::P1, "Test Gate");
    let sirens = [(); 2].map(|()| g.put(Seat::P1, "Test Siren"));
    for siren in sirens {
        g.resolve(siren, &LURES, Some(raider));
    }
    g.resolve(sirens[0], &LURES, Some(bear));
    let d = attackers(&mut g);
    assert_eq!(options(&d), [Opt::attack(bear), Opt::attack(raider)]);
    g.pick(&d, Opt::attack(bear));
    // The bear attacks P2 and the raider P1, each without asking.
    g.decide();
    assert_eq!(g.s.defending_player(bear), Some(Seat::P2));
    assert_eq!(g.s.defending_player(raider), Some(Seat::P1));
}

/// The flunky can't attack alone. With one opponent and one place it can't attack at all. With two
/// opponents the other creature, which must attack and can't attack its owner, P2, can attack only
/// P1, so the flunky leaves it the place.
#[test]
fn a_creature_that_needs_company_leaves_it_a_place() {
    let mut g = gated(2);
    let flunky = g.put(Seat::P0, "Test Flunky");
    let bear = g.put(Seat::P0, "Test Bear");
    g.put(Seat::P1, "Test Gate");
    let d = attackers(&mut g);
    assert_eq!(options(&d), [Opt::Done, Opt::attack(bear)]);
    assert!(!g.s.object(flunky).is_attacking());

    let mut g = gated(3);
    let flunky = g.put(Seat::P0, "Test Flunky");
    let exile = g.put(Seat::P2, "Test Exile");
    g.s.board().set_controller(exile, Seat::P0);
    crate::facade::rederive(&mut g.s, &g.t).unwrap();
    g.put(Seat::P1, "Test Gate");
    // P1 is asked for blockers, so the game stops there.
    g.put(Seat::P1, "Test Bear");
    let d = attackers(&mut g);
    g.pick(&d, Opt::attack(flunky));
    g.decide();
    assert_eq!(g.s.defending_player(flunky), Some(Seat::P2));
    assert_eq!(g.s.defending_player(exile), Some(Seat::P1));
}

/// Every declaration of many boards, each with a limit on attacking one or two players beside other
/// requirements, restrictions and costs.
#[test]
fn seeded_boards_agree_with_the_reference() {
    let mut boards = 0;
    for seed in 0..300u32 {
        let mut bits = seed.wrapping_mul(0x9e37_79b9) ^ 0x5bd1_e995;
        let mut roll = |n: u32| {
            bits ^= bits << 13;
            bits ^= bits >> 17;
            bits ^= bits << 5;
            bits % n
        };
        let seats = 2 + roll(3) as usize;
        let mut g = gated(seats);
        let mut creatures = vec![g.put(Seat::P0, "Test Bear"), g.put(Seat::P0, "Test Raider")];
        if roll(2) == 0 {
            creatures.push(g.put(Seat::P0, "Test Bear"));
        }
        for name in [
            "Test Flunky",
            "Test Hermit",
            "Test Squad",
            "Test Follower",
            "Test Shy",
        ] {
            if roll(4) == 0 {
                creatures.push(g.put(Seat::P0, name));
            }
        }
        g.put(Seat::P1, "Test Gate");
        let last = if seats > 2 { Seat::P2 } else { Seat::P1 };
        if roll(3) == 0 {
            g.put(last, "Test Gate");
        }
        for name in [
            "Test Trove",
            "Test Hedge",
            "Test Refuge",
            "Test Narrows",
            "Test Curfew",
            "Test Toll",
        ] {
            if roll(5) == 0 {
                let whose = if roll(2) == 0 { Seat::P1 } else { last };
                g.put(whose, name);
            }
        }
        if roll(3) == 0 {
            g.enter(Seat::P1, "Test Walker");
        }
        for (name, ability) in [
            ("Test Siren", &LURES),
            ("Test Siren", &LURES),
            ("Test Goader", &GOAD),
        ] {
            if roll(2) == 0 {
                let whose = if roll(3) > 0 { Seat::P1 } else { last };
                let source = g.put(whose, name);
                let target = creatures[roll(creatures.len() as u32) as usize];
                g.resolve(source, ability, Some(target));
            }
        }
        // A board on which no creature can attack, or one is declared unasked, has nothing to check.
        let mut d = g.decide();
        while d.kind == DecisionKind::Priority && g.s.turn().step() != TurnStep::DeclareAttackers {
            g.pick(&d, Opt::Pass);
            d = g.decide();
        }
        let undeclared = !creatures
            .iter()
            .any(|&slot| g.s.object(slot).is_attacking());
        if d.kind == DecisionKind::Attacker && undeclared {
            verify_all_paths(&g.s, &g.t);
            boards += 1;
        }
    }
    assert!(boards > 180, "only {boards} boards ask for attackers");
}
