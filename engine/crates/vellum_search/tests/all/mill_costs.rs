//! The rollout policy's score for an activated ability whose cost mills and whose only effect
//! adds mana, as Millikin's "{T}, Mill a card: Add {C}.": 0, so a rollout never mills its own
//! library for mana it does not spend.

use vellum_cards::{CARDS, names};
use vellum_engine::{
    Choice, Format, GameTable, Opt, Profile, Replay, Scratch, Seat, State, Step, TurnStep, Zone,
    next, observe,
};
use vellum_search::RolloutPolicy;

#[test]
fn milling_for_mana_scores_zero() {
    let deck = &[(1, names::MILLIKIN), (20, names::PLAINS)][..];
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [deck, deck]).unwrap();
    let mut s: State = State::new(&t, 0, Profile::SMART).unwrap();
    s.board().begin_at(3, Seat::P0, TurnStep::PrecombatMain);
    for slot in s.library(Seat::P0).to_vec() {
        if s.definition_name(&t, slot) == names::MILLIKIN {
            s.board().place(slot, Zone::Battlefield).unwrap();
        }
    }
    let mut x = Scratch::new();
    let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
        panic!("the game ended");
    };
    let policy = RolloutPolicy::new(&t);
    let obs = observe(&s, &t, &mut x, d.decider);
    let scores = policy.scores(&t, obs, &d);
    let activate = (0..d.len())
        .find(|&i| {
            matches!(
                d.candidates.option(Choice(i as u16)),
                Some(Opt::Activate { .. })
            )
        })
        .expect("Millikin's ability is offered");
    assert_eq!(scores[activate], Some(0));
}
