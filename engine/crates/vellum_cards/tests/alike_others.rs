//! "Another creature" and "no other creatures" count the twins of a token that shares a slot with
//! it: a stack of three tokens plays as three tokens with a slot each.

use vellum_cards::names;
use vellum_engine::ids::{LargeSlot, Seat};
use vellum_engine::{
    DecisionKind, GameTable, Large, Opt, Replay, Scratch, State, Step, TurnStep, apply, next,
};

use crate::million_tokens::{choose, large_game, options, put_token_stack, total_by_name};

/// A game in which the player to act has `count` tokens of `name` in one slot.
fn stack_of(name: &'static str, count: u64) -> (GameTable, State<Large>, LargeSlot) {
    let (t, mut s) = large_game(&[(1, name), (20, names::SWAMP)], &[(20, names::PLAINS)]);
    let stack = put_token_stack(&t, &mut s, Seat::P0, name, count);
    (t, s, stack)
}

fn three_of(name: &'static str) -> (GameTable, State<Large>, LargeSlot) {
    stack_of(name, 3)
}

/// Plays the first option of every decision, except that it takes an option `wanted` names, until
/// `done`.
fn play(
    t: &GameTable,
    s: &mut State<Large>,
    wanted: impl Fn(Opt<Large>) -> bool,
    done: impl Fn(&State<Large>, DecisionKind) -> bool,
) {
    let mut x = Scratch::new();
    for _ in 0..200 {
        let Step::Decide(d) = next(s, t, &mut x, &mut Replay) else {
            panic!("unexpected game over");
        };
        if done(s, d.kind) {
            return;
        }
        let at = options(&d)
            .position(&wanted)
            .or_else(|| options(&d).position(|opt| matches!(opt, Opt::Pass)))
            .unwrap_or(0);
        apply(s, t, &mut x, &mut Replay, vellum_engine::Choice(at as u16));
    }
    panic!("the game did not get there");
}

/// Whether the turn has passed to the opponent, whose land drop is a decision.
fn opponents_turn(s: &State<Large>, _: DecisionKind) -> bool {
    s.turn().active() == Seat::P1
}

#[test]
fn a_token_may_sacrifice_its_twin_and_stays() {
    let (t, mut s, stack) = three_of(names::CARTEL_ARISTOCRAT);
    let mut x = Scratch::new();
    let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
        panic!("unexpected game over");
    };
    let activate = |opt| matches!(opt, Opt::Activate { slot, .. } if slot == stack);
    choose(&t, &mut s, &d, activate);
    play(&t, &mut s, |_| false, |s, _| s.stack().is_empty());
    assert_eq!(total_by_name(&t, &s, names::CARTEL_ARISTOCRAT), 2);
}

#[test]
fn a_token_that_taps_itself_sacrifices_a_twin() {
    let (t, mut s, stack) = three_of(names::VERMIN_GORGER);
    let mut x = Scratch::new();
    let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
        panic!("unexpected game over");
    };
    let activate = |opt| matches!(opt, Opt::Activate { slot, .. } if slot == stack);
    choose(&t, &mut s, &d, activate);
    play(&t, &mut s, |_| false, |s, _| s.stack().is_empty());
    assert_eq!(total_by_name(&t, &s, names::VERMIN_GORGER), 2);
    assert_eq!(s.player(Seat::P1).life(), 18);
}

#[test]
fn a_token_told_to_sacrifice_another_creature_takes_a_twin() {
    // With two there is nothing to choose: one trigger takes the twin, and the twin's trigger,
    // its source gone, takes the other. With three, how many survive is the player's choice.
    let (t, mut s, _) = stack_of(names::DEMONIC_TASKMASTER, 2);
    // Past the upkeep of its controller's next turn.
    let next_turn = s.turn().number() + 2;
    play(
        &t,
        &mut s,
        |_| false,
        |s, _| {
            s.turn().number() >= next_turn
                && s.turn().step() >= TurnStep::Draw
                && s.stack().is_empty()
        },
    );
    assert_eq!(total_by_name(&t, &s, names::DEMONIC_TASKMASTER), 0);
}

#[test]
fn a_token_with_twins_controls_other_creatures() {
    let (t, mut s, _) = three_of(names::EMPEROR_CROCODILE);
    play(&t, &mut s, |_| false, opponents_turn);
    assert_eq!(total_by_name(&t, &s, names::EMPEROR_CROCODILE), 3);
}

#[test]
fn a_colorless_token_with_twins_stays_on_the_battlefield() {
    let (t, mut s, _) = three_of(names::DUST_STALKER);
    play(&t, &mut s, |_| false, opponents_turn);
    assert_eq!(total_by_name(&t, &s, names::DUST_STALKER), 3);
}

#[test]
fn each_token_may_target_another_of_its_stack() {
    let (t, mut s, _) = three_of(names::HARADRIM_SPEARMASTER);
    play(
        &t,
        &mut s,
        |_| false,
        |s, _| s.turn().step() >= TurnStep::DeclareAttackers && s.stack().is_empty(),
    );
    let pumped: u64 = (s.battlefield().iter().copied())
        .filter(|&slot| s.definition_name(&t, slot) == names::HARADRIM_SPEARMASTER)
        .map(|slot| (s.power(&t, slot) as u64 - 2) * s.multiplicity(slot))
        .sum();
    assert_eq!(pumped, 3, "each of the three triggers gives +1/+0");
}
