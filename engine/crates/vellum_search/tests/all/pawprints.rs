//! The rollout policy's modes for a spell with a budget of pawprints: it spends all of it where
//! the modes offered can, never casting Season of Loss with fewer modes than it could have.

use vellum_cards::{CARDS, names};
use vellum_engine::{
    Choice, DecisionKind, Format, GameTable, Opt, Profile, Replay, Scratch, Seat, State, Step,
    TurnStep, Zone, apply, next, observe,
};
use vellum_search::RolloutPolicy;

/// The modes the policy picks for `card`, cast with five of `land` and nothing else in play.
fn modes(card: &'static str, land: &'static str) -> Vec<u8> {
    let deck = &[(1, card), (20, land)];
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [deck, deck]).unwrap();
    let mut s: State = State::new(&t, 0, Profile::SMART).unwrap();
    s.board().begin_at(3, Seat::P0, TurnStep::PrecombatMain);
    let mut lands = 0;
    for slot in s.library(Seat::P0).to_vec() {
        if s.definition_name(&t, slot) == card {
            s.board().place(slot, Zone::Hand).unwrap();
        } else if lands < 5 {
            lands += 1;
            s.board().place(slot, Zone::Battlefield).unwrap();
        }
    }
    let mut x = Scratch::new();
    let policy = RolloutPolicy::new(&t);
    let mut picked = Vec::new();
    loop {
        let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
            panic!("the game ended");
        };
        let choice = match d.kind {
            DecisionKind::Priority if s.stack().is_empty() => (0..d.len())
                .map(Choice::at)
                .find(|&c| matches!(d.candidates.option(c), Some(Opt::Cast { .. })))
                .expect("the spell is offered"),
            DecisionKind::Mode => {
                let choice = policy.choose(&t, observe(&s, &t, &mut x, d.decider), &d);
                if let Some(Opt::Number(mode)) = d.candidates.option(choice) {
                    picked.push(mode);
                }
                choice
            }
            _ => return picked,
        };
        apply(&mut s, &t, &mut x, &mut Replay, choice);
    }
}

#[test]
fn a_rollout_spends_the_whole_budget() {
    // Every mode is legal: three pawprints and two.
    assert_eq!(modes(names::SEASON_OF_LOSS, names::SWAMP), [1, 2]);
    // With nothing to target only the Rabbit is legal, five times.
    assert_eq!(
        modes(names::SEASON_OF_THE_BURROW, names::PLAINS),
        [0, 0, 0, 0, 0]
    );
}
