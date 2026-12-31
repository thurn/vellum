//! Levelling one of several identical tokens in a `Large` game, where one slot stands for all of
//! them. What such a token is depends on its own level counters.

use crate::million_tokens::{choose, large_game, options, put_card, put_token_stack};
use vellum_card::CounterKind;
use vellum_cards::names;
use vellum_engine::ids::{LargeSlot, Seat};
use vellum_engine::{
    Choice, Decision, DecisionKind, GameTable, Large, Opt, Replay, Scratch, State, Step, Zone,
    apply, check_references, next,
};

/// The next decision, with the engine's fast paths checked against their reference recompute.
fn decide(t: &GameTable, s: &mut State<Large>) -> Decision<Large> {
    let step = next(s, t, &mut Scratch::new(), &mut Replay);
    check_references(s, t).unwrap();
    match step {
        Step::Decide(d) => d,
        Step::Over(over) => panic!("the game ended: {over:?}"),
    }
}

fn pass(t: &GameTable, s: &mut State<Large>, d: &Decision<Large>) {
    let at = options(d)
        .position(|opt| matches!(opt, Opt::Pass | Opt::Done))
        .unwrap_or(0);
    apply(s, t, &mut Scratch::new(), &mut Replay, Choice::at(at));
}

/// Levels one of three `name` tokens `levels` times, then lets turns pass. It gets the power and
/// toughness `leveled`, and the other two stay `unleveled`.
fn level_one_of_three(
    name: &'static str,
    land: &'static str,
    levels: u64,
    unleveled: (i64, i64),
    leveled: (i64, i64),
) {
    let (t, mut s) = large_game(&[(1, name), (30, land)], &[(30, names::PLAINS)]);
    for _ in 0..8 {
        put_card(&t, &mut s, Seat::P0, land, Zone::Battlefield);
    }
    let stack = put_token_stack(&t, &mut s, Seat::P0, name, 3);
    let mut one: Option<LargeSlot> = None;
    let mut done = 0;
    while done < levels {
        let d = decide(&t, &mut s);
        let of = one.unwrap_or(stack);
        choose(
            &t,
            &mut s,
            &d,
            |opt| matches!(opt, Opt::Activate { slot, .. } if slot == of),
        );
        loop {
            let d = decide(&t, &mut s);
            if d.kind == DecisionKind::Priority && s.stack().is_empty() {
                break;
            }
            pass(&t, &mut s, &d);
        }
        done += 1;
        one = s
            .battlefield()
            .iter()
            .copied()
            .find(|&slot| s.counters_of(slot, CounterKind::Level) == done);
        assert!(one.is_some(), "no token has {done} level counters");
    }
    let one = one.unwrap();
    let start = s.turn().number();
    let check = |s: &State<Large>| {
        assert_eq!(s.multiplicity(one), 1);
        assert_eq!(s.multiplicity(stack), 2);
        assert_eq!(s.counters_of(stack, CounterKind::Level), 0);
        let pt = |slot| (s.power(&t, slot), s.toughness(&t, slot));
        assert_eq!(pt(one), leveled);
        assert_eq!(pt(stack), unleveled);
    };
    check(&s);
    while s.turn().number() < start + 3 {
        let d = decide(&t, &mut s);
        pass(&t, &mut s, &d);
    }
    check(&s);
}

#[test]
fn one_of_three_enclave_cryptologists_levels_up_alone() {
    level_one_of_three(
        names::ENCLAVE_CRYPTOLOGIST,
        names::ISLAND,
        1,
        (0, 1),
        (0, 1),
    );
}

#[test]
fn one_of_three_kargan_dragonlords_levels_up_alone() {
    level_one_of_three(names::KARGAN_DRAGONLORD, names::MOUNTAIN, 4, (2, 2), (4, 4));
}

#[test]
fn zz_probe_random_play() {
    for name in [names::ENCLAVE_CRYPTOLOGIST, names::KARGAN_DRAGONLORD] {
        let land = if name == names::KARGAN_DRAGONLORD { names::MOUNTAIN } else { names::ISLAND };
        for seed in 1u64..200 {
            let (t, mut s) = large_game(&[(1, name), (30, land)], &[(1, name), (30, land)]);
            for p in [Seat::P0, Seat::P1] {
                for _ in 0..8 {
                    put_card(&t, &mut s, p, land, Zone::Battlefield);
                }
                put_token_stack(&t, &mut s, p, name, 3);
            }
            let mut rng = seed;
            let mut trail = Vec::new();
            for step in 0..600 {
                let got = next(&mut s, &t, &mut Scratch::new(), &mut Replay);
                if let Err(v) = check_references(&s, &t) {
                    panic!("{name} seed {seed} step {step}: {v:?}\n{:?}", &trail[trail.len().saturating_sub(12)..]);
                }
                let Step::Decide(d) = got else { break };
                rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                let mut at = ((rng >> 33) as usize) % d.len();
                let act = options(&d).position(|o| matches!(o, Opt::Activate { .. }));
                if let Some(a) = act.filter(|_| (rng >> 20) & 1 == 0) {
                    at = a;
                }
                trail.push((d.kind, d.candidates.option(Choice::at(at))));
                apply(&mut s, &t, &mut Scratch::new(), &mut Replay, Choice::at(at));
            }
        }
    }
}
