//! The rollout policy's score for a spell that costs its caster every permanent and their hand, as
//! Kaervek's Spite does: 0 unless the life its target loses wins the game at once.

use vellum_cards::{CARDS, names};
use vellum_engine::{
    Choice, Format, GameTable, Opt, Profile, Replay, Scratch, Seat, State, Step, TurnStep, Zone,
    next, observe,
};
use vellum_search::RolloutPolicy;

/// The score of casting Kaervek's Spite with the opponent at `life`.
fn score_against(life: i16) -> i32 {
    let mine = &[(1, names::KAERVEKS_SPITE), (20, names::SWAMP)][..];
    let theirs = &[(20, names::FOREST)][..];
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [mine, theirs]).unwrap();
    let mut s: State = State::new(&t, 0, Profile::SMART).unwrap();
    s.board().begin_at(3, Seat::P0, TurnStep::PrecombatMain);
    s.board().set_life(Seat::P1, life);
    let mut swamps = 0;
    for slot in s.library(Seat::P0).to_vec() {
        let name = s.definition_name(&t, slot);
        swamps += usize::from(name == names::SWAMP);
        if name == names::KAERVEKS_SPITE {
            s.board().place(slot, Zone::Hand).unwrap();
        } else if swamps <= 3 {
            s.board().place(slot, Zone::Battlefield).unwrap();
        }
    }
    let mut x = Scratch::new();
    let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
        panic!("the game ended");
    };
    let obs = observe(&s, &t, &mut x, d.decider);
    let scores = RolloutPolicy::new(&t).scores(&t, obs, &d);
    let cast = (0..d.len())
        .find(|&i| {
            let option = d.candidates.option(Choice::at(i));
            matches!(option, Some(Opt::Cast { .. }))
        })
        .expect("Kaervek's Spite is offered");
    scores[cast].expect("a score for the spell")
}

#[test]
fn a_rollout_gives_up_everything_only_to_win() {
    assert_eq!(score_against(20), 0);
    assert_eq!(score_against(6), 0, "6 life leaves 1");
    assert!(score_against(5) > 0, "5 life is lost");
}
