//! What a rollout pays for "As this enters, pay any amount of life", as Phyrexian Processor asks:
//! half of its life, so that it never loses the game by paying.

use vellum_cards::{CARDS, names};
use vellum_engine::card::Purpose;
use vellum_engine::{
    Choice, DecisionKind, Format, GameTable, Opt, Profile, Replay, Scratch, Seat, State, Step,
    TurnStep, Zone, next, observe,
};
use vellum_search::RolloutPolicy;

/// The life that a player at `life` pays as Phyrexian Processor enters.
fn paid_at(life: i16) -> u8 {
    let mine = &[(1, names::PHYREXIAN_PROCESSOR), (20, names::SWAMP)][..];
    let theirs = &[(20, names::FOREST)][..];
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [mine, theirs]).unwrap();
    let mut s: State = State::new(&t, 0, Profile::SMART).unwrap();
    s.board().begin_at(3, Seat::P0, TurnStep::PrecombatMain);
    s.board().set_life(Seat::P0, life);
    let mut swamps = 0;
    for slot in s.library(Seat::P0).to_vec() {
        let name = s.definition_name(&t, slot);
        if name == names::PHYREXIAN_PROCESSOR {
            s.board().place(slot, Zone::Hand).unwrap();
        } else if swamps < 4 {
            swamps += 1;
            s.board().place(slot, Zone::Battlefield).unwrap();
        }
    }
    let mut x = Scratch::new();
    for _ in 0..20 {
        let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
            panic!("the game ended");
        };
        if d.kind == DecisionKind::Mode && d.prompt.purpose == Purpose::PayAnyLife {
            let obs = observe(&s, &t, &mut x, d.decider);
            let scores = RolloutPolicy::new(&t).scores(&t, obs, &d);
            let best = (0..d.len()).max_by_key(|&i| scores[i]).unwrap();
            let Some(Opt::Number(paid)) = d.candidates.option(Choice::at(best)) else {
                panic!("an amount of life");
            };
            return paid;
        }
        let cast = (0..d.len())
            .map(Choice::at)
            .find(|&c| matches!(d.candidates.option(c), Some(Opt::Cast { .. })));
        let pass = || {
            (0..d.len())
                .map(Choice::at)
                .find(|&c| d.candidates.option(c) == Some(Opt::Pass))
        };
        let choice = cast.or_else(pass).unwrap_or(Choice(0));
        vellum_engine::apply(&mut s, &t, &mut x, &mut Replay, choice);
    }
    panic!("Phyrexian Processor never asked");
}

#[test]
fn a_rollout_pays_half_its_life_as_a_permanent_enters() {
    assert_eq!(paid_at(20), 10);
    assert_eq!(paid_at(7), 3);
    assert_eq!(paid_at(1), 0, "its last life is never paid");
}
