use vellum_card::Prompt;
use vellum_card::prompt::Purpose;

use super::*;
use crate::decision::{Candidates, Decision, DecisionKind};
use crate::event::Sink;
use crate::fixed::Fixed;
use crate::ids::{Slot, SlotId};
use crate::profile::Profile;
use crate::state::State;

/// A paused resolution keeps what each player knew at its first pause through every
/// later one, and resuming it gives exactly that back: a run of the body never starts
/// knowing what an earlier run showed after a question.
#[test]
fn resuming_gives_back_what_was_known_at_the_first_pause() {
    let [known, first, second] = [0, 1, 2].map(Slot::from_index);
    let question = Decision {
        player: Seat::P0,
        decider: Seat::P0,
        kind: DecisionKind::Priority,
        candidates: Candidates::Objects(Bitboard::EMPTY),
        prompt: Prompt::new(Purpose::ALL[0]),
        about: Bitboard::EMPTY,
        filter: None,
    };
    let mut s = State::<Small>::empty(Profile::EXACT);
    s.board().set_known(Seat::P0, known, true);
    let began = s.knowledge();

    // Two runs pause, each after a card was shown that the one before had not shown.
    s.pause_resolution(Fixed::default(), 0, &0, question, false);
    s.look(&mut Sink::default(), Seat::P0, Bitboard::single(first));
    s.pause_resolution(Fixed::default(), 0, &0, question, false);
    s.look(&mut Sink::default(), Seat::P1, Bitboard::single(second));
    assert!(s.knows(Seat::P0, first) && s.knows(Seat::P1, second));

    let revealed = s.resume_resolution();
    assert_eq!(revealed, [first, second].into_iter().collect());
    assert!(s.knowledge() == began && s.knows(Seat::P0, known));
    assert_eq!(*s.pending(), Pending::None);

    // With no resolution paused there is nothing to give back.
    s.look(&mut Sink::default(), Seat::P0, Bitboard::single(first));
    s.ask(Pending::Mulligans);
    assert!(s.resume_resolution().is_empty());
    assert!(s.knows(Seat::P0, first));
    assert_eq!(*s.pending(), Pending::None);
}

/// A random pick and a numeric outcome can have the same stored value.
/// Only the pick follows the object into the second player's wider deck.
#[test]
fn widening_relocates_random_cards_but_keeps_rolls_and_player_choices_distinct() {
    use crate::layout::Large;
    use crate::relayout::Relayout;

    let picked = Slot::deck(Seat::P1, 2);
    let hidden = Slot::deck(Seat::P1, 4);
    let card = hidden_pick_answer::<Small>(Some(picked));
    let mut sink = Sink::<Small>::off();
    let ask = &mut sink.asking;
    ask.begin(&[], true).unwrap();
    assert_eq!(ask.random_pick(), None);
    ask.note_random(card).unwrap();
    ask.note_random(card).unwrap();
    ask.end();

    let mut state = State::<Small>::empty(Profile::EXACT);
    let question = Decision {
        player: Seat::P1,
        decider: Seat::P1,
        kind: DecisionKind::Priority,
        candidates: Candidates::Objects(Bitboard::EMPTY),
        prompt: Prompt::new(Purpose::ALL[0]),
        about: Bitboard::EMPTY,
        filter: None,
    };
    let (record, random) = ask.take_record();
    state.pause_resolution(record, random, &ask.random_slots(), question, true);
    state
        .record_answer(hidden_pick_answer::<Small>(Some(hidden)))
        .unwrap();
    let wide = state.widen();
    let resolution = wide.pending().paused().unwrap();
    let wide_pick = hidden_pick_answer::<Large>(picked.to());
    assert_ne!(wide_pick, u16::from(card));
    assert_eq!(
        resolution.record.as_slice(),
        &[
            wide_pick,
            u16::from(card),
            hidden_pick_answer::<Large>(hidden.to())
        ]
    );
    assert_eq!(
        resolution.hidden_picks().collect::<Vec<_>>(),
        [hidden.to::<crate::ids::LargeSlot>().unwrap()]
    );
    assert_eq!(resolution.answers().count(), 1);

    let mut replay = Sink::<Large>::off();
    let ask = &mut replay.asking;
    ask.begin_replaying(resolution.record.as_slice(), &resolution.random, true)
        .unwrap();
    assert_eq!(ask.random_pick().copied(), Some(wide_pick));
    assert_eq!(ask.random_outcome(), Some(u16::from(card)));
    ask.end();
    assert_eq!(ask.random_slots(), [1]);
    let narrowed: Resolving<Small> = resolution.relayout();
    assert_eq!(&narrowed, state.pending().paused().unwrap());
}

/// A `Large` record grows, and every entry of it can be a random outcome or a hidden pick.
#[test]
fn a_large_record_marks_entries_past_the_32_of_a_small_one() {
    use crate::layout::Large;
    use crate::relayout::Relayout;

    let question = Decision {
        player: Seat::P0,
        decider: Seat::P0,
        kind: DecisionKind::Priority,
        candidates: Candidates::Objects(Bitboard::EMPTY),
        prompt: Prompt::new(Purpose::ALL[0]),
        about: Bitboard::EMPTY,
        filter: None,
    };
    let mut small = Sink::<Small>::off().asking;
    small.begin(&[], true).unwrap();
    for _ in 0..32 {
        small.note_random(1).unwrap();
    }
    assert!(small.note_random(1).is_err());

    let mut large = Sink::<Large>::off().asking;
    large.begin(&[], true).unwrap();
    for outcome in 0..40 {
        large.note_random(outcome).unwrap();
    }
    large.end();
    let (record, random) = large.take_record();
    let mut state = State::<Small>::empty(Profile::EXACT).widen();
    state.pause_resolution(record, random, &large.random_slots(), question, true);
    let hidden = Slot::deck(Seat::P1, 4)
        .to::<crate::ids::LargeSlot>()
        .unwrap();
    (state.record_answer(hidden_pick_answer::<Large>(Some(hidden)))).unwrap();

    let paused = state.pending().paused().unwrap();
    assert_eq!(paused.hidden_picks().collect::<Vec<_>>(), [hidden]);
    assert_eq!(
        paused.answers().collect::<Vec<_>>(),
        [hidden_pick_answer::<Large>(Some(hidden))]
    );
    assert_eq!(paused, &paused.relayout::<Large>());

    large
        .begin_replaying(paused.record.as_slice(), &paused.random, true)
        .unwrap();
    for outcome in 0..40 {
        assert_eq!(large.random_outcome(), Some(outcome));
    }
    assert_eq!(large.random_outcome(), None);
    assert!(large.recorded_index().is_some());
}
