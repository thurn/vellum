//! "Move any number of +1/+1 counters" from a creature with more counters than one choice can
//! list. `Small` has no room for the numbers, and `Large` offers some of them, all of the counters
//! among them.

use vellum_cards::{CARDS, names};
use vellum_engine::UnsignedNumber as _;
use vellum_engine::card::Purpose;
use vellum_engine::state::CounterKind;
use vellum_engine::{
    Choice, GameTable, Large, Layout, Opt, Outcome, Replay, Scratch, StallReason, State, Step,
    apply, next,
};
use vellum_scenario::prelude::Permanent;
use vellum_scenario::{Live, P0, Scenario};

/// Passes until the counters are to be chosen, and returns the numbers offered.
fn numbers<L: Layout>(s: &mut State<L>, t: &GameTable) -> Result<Vec<u64>, Outcome> {
    let mut scratch = Scratch::new();
    for _ in 0..40 {
        match next(s, t, &mut scratch, &mut Replay) {
            Step::Decide(d) if d.prompt.purpose == Purpose::PutCounters => {
                return Ok((0..d.candidates.len())
                    .filter_map(|at| match d.candidates.option(Choice::at(at)) {
                        Some(Opt::Number(n)) => Some(n.to_u64()),
                        _ => None,
                    })
                    .collect());
            }
            Step::Decide(_) => apply(s, t, &mut scratch, &mut Replay, Choice(0)),
            Step::Over(outcome) => return Err(outcome),
        }
    }
    panic!("no counters were moved");
}

#[test]
fn two_hundred_counters_are_offered_in_a_short_list_and_all_move() {
    const SCENARIO: &Scenario = &Scenario::new("Scrounging Bandar with 200 counters").permanents(
        P0,
        const {
            &[
                Permanent::new(names::SCROUNGING_BANDAR).counters(CounterKind::PlusOne, 200),
                Permanent::new(names::GRIZZLY_BEARS),
            ]
        },
    );
    let live = Live::new(&CARDS, SCENARIO).unwrap();
    let t = live.table();
    assert_eq!(
        numbers(&mut live.state().clone(), t),
        Err(Outcome::Stalled(StallReason::Capacity))
    );

    let mut s: State<Large> = live.state().widen();
    let offered = numbers(&mut s, t).unwrap();
    assert!(offered.len() <= 64, "{offered:?}");
    assert_eq!(offered.first(), Some(&0));
    assert_eq!(offered.last(), Some(&200));

    let most = Choice::at(offered.len() - 1);
    let mut scratch = Scratch::new();
    apply(&mut s, t, &mut scratch, &mut Replay, most);
    let _ = next(&mut s, t, &mut scratch, &mut Replay);
    // Bandar died with no counters left, and the Bears have every one.
    let counters: Vec<u64> = (s.battlefield().iter())
        .map(|&slot| s.counters_of(slot, CounterKind::PlusOne))
        .collect();
    assert_eq!(counters, [200]);
}
