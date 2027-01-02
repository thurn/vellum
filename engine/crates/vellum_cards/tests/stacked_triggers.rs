//! Triggered abilities of stacked tokens at steps, on events, and when visiting Attractions:
//! intervening "if" conditions must be re-checked for each copy (CR 603.4), each stacked Attraction
//! counts toward Attractions visited this turn (CR 701.52a), and each stacked token that changes
//! control must be handled individually.

use crate::million_tokens::{large_game, options, put_card, put_token_stack, total_by_name};
use vellum_cards::names;
use vellum_engine::ids::Seat;
use vellum_engine::{
    Choice, DecisionKind, GameTable, Large, Opt, Replay, Scratch, State, Step, TurnStep, Zone,
    apply, next, rederive,
};

fn game_with(p0: &[&'static str], p1: &[&'static str]) -> (GameTable, State<Large>) {
    let deck = |extra: &[&'static str]| {
        let mut d: Vec<(u8, &str)> = extra.iter().map(|&n| (1, n)).collect();
        d.push((20, names::ISLAND));
        d
    };
    large_game(&deck(p0), &deck(p1))
}

fn pass_until(t: &GameTable, s: &mut State<Large>, mut stop: impl FnMut(&State<Large>) -> bool) {
    for _ in 0..400 {
        if stop(s) {
            return;
        }
        match next(s, t, &mut Scratch::new(), &mut Replay) {
            Step::Decide(d) => {
                let choice = if d.kind == DecisionKind::Priority {
                    let pass = options(&d)
                        .position(|opt| matches!(opt, Opt::Pass))
                        .expect("pass option");
                    Choice::at(pass)
                } else {
                    Choice::at(0)
                };
                apply(s, t, &mut Scratch::new(), &mut Replay, choice);
            }
            Step::Over(_) => return,
        }
    }
    panic!(
        "did not reach stop condition at turn {} {:?}",
        s.turn().number(),
        s.turn().step()
    );
}

fn count_controlled(t: &GameTable, s: &State<Large>, player: Seat, name: &str) -> u64 {
    s.battlefield()
        .iter()
        .copied()
        .filter(|&slot| s.controller(slot) == player && s.definition_name(t, slot) == name)
        .map(|slot| s.multiplicity(slot))
        .sum()
}

/// Three stacked Spirit Mirrors trigger at upkeep, but only the first creates a Reflection token
/// because the intervening "if" fails once a Reflection exists (CR 603.4).
#[test]
fn spirit_mirror_stack_creates_one_reflection() {
    let (t, mut s) = game_with(&[names::SPIRIT_MIRROR], &[]);
    put_token_stack(&t, &mut s, Seat::P0, names::SPIRIT_MIRROR, 3);
    let start = s.turn().number();
    pass_until(&t, &mut s, |s| {
        s.turn().number() >= start + 2
            && s.turn().active() == Seat::P0
            && s.turn().step() == TurnStep::PrecombatMain
            && s.stack().is_empty()
    });
    assert_eq!(total_by_name(&t, &s, "Reflection Token"), 1);
}

/// Three stacked Demonic Risings trigger at end step when P0 controls exactly one creature, but
/// only the first creates a Demon token (CR 603.4).
#[test]
fn demonic_rising_stack_creates_one_demon() {
    let (t, mut s) = game_with(&[names::DEMONIC_RISING, names::GRIZZLY_BEARS], &[]);
    put_token_stack(&t, &mut s, Seat::P0, names::DEMONIC_RISING, 3);
    put_card(
        &t,
        &mut s,
        Seat::P0,
        names::GRIZZLY_BEARS,
        Zone::Battlefield,
    );
    rederive(&mut s, &t).unwrap();
    let start = s.turn().number();
    pass_until(&t, &mut s, |s| {
        s.turn().number() > start && s.stack().is_empty()
    });
    assert_eq!(total_by_name(&t, &s, "Demon Token"), 1);
}

/// Three stacked Ophiomancers trigger at upkeep, but only the first creates a Snake token (CR 603.4).
#[test]
fn ophiomancer_stack_creates_one_snake() {
    let (t, mut s) = game_with(&[names::OPHIOMANCER], &[]);
    put_token_stack(&t, &mut s, Seat::P0, names::OPHIOMANCER, 3);
    let start = s.turn().number();
    pass_until(&t, &mut s, |s| {
        s.turn().number() > start
            && s.turn().active() == Seat::P1
            && s.turn().step() == TurnStep::PrecombatMain
            && s.stack().is_empty()
    });
    assert_eq!(total_by_name(&t, &s, "Snake Token"), 1);
}

/// Three stacked Risky Moves all pass to P1 at P1's upkeep.
#[test]
fn risky_move_stack_passes_all_three() {
    let (t, mut s) = game_with(&[names::RISKY_MOVE], &[]);
    put_token_stack(&t, &mut s, Seat::P0, names::RISKY_MOVE, 3);
    let start = s.turn().number();
    pass_until(&t, &mut s, |s| {
        s.turn().number() > start
            && s.turn().active() == Seat::P1
            && s.turn().step() == TurnStep::PrecombatMain
            && s.stack().is_empty()
    });
    let p0 = count_controlled(&t, &s, Seat::P0, names::RISKY_MOVE);
    let p1 = count_controlled(&t, &s, Seat::P1, names::RISKY_MOVE);
    assert_eq!((p0, p1), (0, 3));
}
