//! The rollout policy's score for an activated ability that costs life equal to an amount, as
//! Murderous Betrayal's "{B}{B}, Pay half your life, rounded up: Destroy target nonblack creature":
//! 0 where 5 life or less would be left, so a rollout never pays its last life by choice.

use vellum_cards::{CARDS, names};
use vellum_engine::{
    Choice, Format, GameTable, Opt, Profile, Replay, Scratch, Seat, State, Step, TurnStep, Zone,
    next, observe,
};
use vellum_search::RolloutPolicy;

/// The score of activating Murderous Betrayal against a creature for a player at `life`.
fn score_at(life: i16) -> i32 {
    let mine = &[(1, names::MURDEROUS_BETRAYAL), (20, names::SWAMP)][..];
    let theirs = &[(1, names::GRIZZLY_BEARS), (20, names::FOREST)][..];
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [mine, theirs]).unwrap();
    let mut s: State = State::new(&t, 0, Profile::SMART).unwrap();
    s.board().begin_at(3, Seat::P0, TurnStep::PrecombatMain);
    s.board().set_life(Seat::P0, life);
    for seat in [Seat::P0, Seat::P1] {
        let mut swamps = 0;
        for slot in s.library(seat).to_vec() {
            let name = s.definition_name(&t, slot);
            swamps += usize::from(name == names::SWAMP);
            if [names::MURDEROUS_BETRAYAL, names::GRIZZLY_BEARS].contains(&name)
                || name == names::SWAMP && swamps <= 2
            {
                s.board().place(slot, Zone::Battlefield).unwrap();
            }
        }
    }
    let mut x = Scratch::new();
    let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
        panic!("the game ended");
    };
    let obs = observe(&s, &t, &mut x, d.decider);
    let scores = RolloutPolicy::new(&t).scores(&t, obs, &d);
    let activate = (0..d.len())
        .find(|&i| {
            let option = d.candidates.option(Choice::at(i));
            matches!(option, Some(Opt::Activate { .. }))
        })
        .expect("Murderous Betrayal's ability is offered");
    scores[activate].expect("a score for the activation")
}

#[test]
fn a_rollout_pays_life_for_an_amount_only_while_it_keeps_enough() {
    assert!(score_at(20) > 0, "half of 20 leaves 10");
    assert_eq!(score_at(10), 0, "half of 10 leaves 5");
    assert_eq!(score_at(1), 0, "half of 1, rounded up, is the last life");
}
