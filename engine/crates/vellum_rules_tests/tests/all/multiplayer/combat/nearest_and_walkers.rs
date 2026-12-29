//! A cost to attack a player's planeswalkers alone ([`Governed::WalkerAttackTax`], CR 508.1h) and
//! "each player may attack only the nearest opponent in the last chosen direction and planeswalkers
//! controlled by that opponent" ([`Governed::AttackNearest`], CR 508.1c), with the players and
//! battles that either leaves out.

use super::*;
use crate::facade::reference::verify_all_paths;
use vellum_card::SeatDirection;

const fn rule(players: Players, what: Governed) -> RuleChange {
    RuleChange {
        players,
        what,
        when: When::AsUsual,
    }
}

/// "Creatures can't attack planeswalkers you control unless their controller pays {1} for each
/// creature they control that's attacking a planeswalker you control."
static WALKER_TAX: RuleChange = rule(Players::You, Governed::WalkerAttackTax(1));
pub(super) static KEEPER: CardDef = vellum_card::card(
    "Test Keeper",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&WALKER_TAX)])],
);

/// "Each player may attack only the nearest opponent to the left and planeswalkers controlled by
/// that opponent.", said by a static ability.
static TO_THE_LEFT: RuleChange = rule(
    Players::EachPlayer,
    Governed::AttackNearest(SeatDirection::Left),
);
pub(super) static LEFT_WALL: CardDef = vellum_card::card(
    "Test Left Wall",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&TO_THE_LEFT)])],
);
static TO_THE_RIGHT: RuleChange = rule(
    Players::EachPlayer,
    Governed::AttackNearest(SeatDirection::Right),
);
pub(super) static RIGHT_WALL: CardDef = vellum_card::card(
    "Test Right Wall",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&TO_THE_RIGHT)])],
);

const DECK: &Decklist = &[
    (20, "Test Land"),
    (4, "Test Bear"),
    (2, "Test Raider"),
    (2, "Test Glutton"),
    (2, "Test Keeper"),
    (1, "Test Left Wall"),
    (1, "Test Right Wall"),
    (1, "Test Toll"),
    (1, "Test Refuge"),
    (1, "Test Walker"),
    (1, "Test Battle"),
];

/// What the creature in `bear` may attack once it is chosen.
fn aims(g: &mut Pod, bear: Slot) -> Vec<Opt<Large>> {
    let d = g.pass_until(DecisionKind::Attacker);
    verify_all_paths(&g.s, &g.t);
    g.pick(&d, Opt::attack(bear));
    g.decide().candidates.options().collect()
}

/// With no mana, the player, the battle they protect and the other opponent are free, and only the
/// taxed player's planeswalker can't be attacked.
#[test]
fn only_the_planeswalkers_of_the_named_player_are_taxed() {
    for lands in [0, 1] {
        let mut g = pod_with(DECK, 3, Seat::P0);
        g.put(Seat::P1, "Test Keeper");
        let walker = g.enter(Seat::P1, "Test Walker");
        let free = g.enter(Seat::P2, "Test Walker");
        let battle = g.enter(Seat::P1, "Test Battle");
        let bear = g.put(Seat::P0, "Test Bear");
        g.put(Seat::P0, "Test Raider");
        for _ in 0..lands {
            g.put(Seat::P0, "Test Land");
        }
        let offered = aims(&mut g, bear);
        let taxed = Opt::Defender(Some(walker));
        assert_eq!(offered.contains(&taxed), lands == 1, "{offered:?}");
        for opt in [
            Opt::AttackPlayer(Seat::P1),
            Opt::AttackPlayer(Seat::P2),
            Opt::Defender(Some(free)),
            Opt::Defender(Some(battle)),
        ] {
            assert!(offered.contains(&opt), "{opt:?} in {offered:?}");
        }
    }
}

/// The nearest opponent and their planeswalker are left, and no battle, not even that opponent's.
/// When that opponent leaves the game, the next one in the same direction is left.
#[test]
fn the_nearest_opponent_is_found_among_the_players_left() {
    for (wall, nearest, then) in [
        ("Test Left Wall", Seat::P1, Seat::P2),
        ("Test Right Wall", Seat::P3, Seat::P2),
    ] {
        for departed in [false, true] {
            let mut g = pod_with(DECK, 4, Seat::P0);
            let wall = g.put(Seat::P2, wall);
            let walkers = [Seat::P1, Seat::P2, Seat::P3].map(|p| (p, g.enter(p, "Test Walker")));
            g.enter(Seat::P1, "Test Battle");
            let bear = g.put(Seat::P0, "Test Bear");
            g.put(Seat::P0, "Test Raider");
            if departed {
                crate::facade::concede(&mut g.s, &g.t, &mut g.x, nearest);
            }
            let left = if departed { then } else { nearest };
            let walker = walkers
                .iter()
                .find(|(p, _)| *p == left)
                .expect("a walker")
                .1;
            assert_eq!(
                aims(&mut g, bear),
                [Opt::AttackPlayer(left), Opt::Defender(Some(walker))],
                "from {wall:?}"
            );
        }
    }
}

/// Every declaration offered on 400 seeded boards of two to four players is one the reference calls
/// legal, and every legal one is offered.
#[test]
fn seeded_boards_match_the_enumerating_reference() {
    let mut declared = 0;
    for seed in 0..400u64 {
        let mut rng = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(1);
        let mut random = |below: usize| {
            rng ^= rng << 13;
            rng ^= rng >> 7;
            rng ^= rng << 17;
            usize::try_from(rng % below as u64).expect("a small number")
        };
        let seats = 2 + random(3);
        let mut g = pod_with(DECK, seats, Seat::P0);
        // Shown only when the test fails.
        println!("seed {seed}: {seats} seats");
        for name in ["Test Bear", "Test Bear", "Test Raider", "Test Glutton"] {
            if random(4) > 0 {
                println!("seed {seed}: {name}");
                g.put(Seat::P0, name);
            }
        }
        for name in ["Test Left Wall", "Test Right Wall"] {
            if random(3) == 0 {
                println!("seed {seed}: {name}");
                g.put(Seat::P0, name);
            }
        }
        let lands = random(5);
        println!("seed {seed}: {lands} lands");
        for _ in 0..lands {
            g.put(Seat::P0, "Test Land");
        }
        for &player in &Seat::ALL[1..seats] {
            let life = 18 + u32::try_from(random(3)).expect("a small number");
            g.s.board().set_life(player, life.into());
            for (name, one_in) in [
                ("Test Keeper", 2),
                ("Test Keeper", 4),
                ("Test Toll", 5),
                ("Test Refuge", 3),
                ("Test Walker", 2),
                ("Test Battle", 5),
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
