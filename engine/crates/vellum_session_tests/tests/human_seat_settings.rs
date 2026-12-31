//! What each human seat of a game of several sets for itself: its priority stops and the
//! session's automatic answers, its pass on to its next stop, and the answers it may take
//! back. One seat's setting never changes another's, and one seat's Undo never takes back
//! another human's answer.

use vellum_cards::CARDS;
use vellum_cards::names::{ISLAND, MEMNITE, SWAMP};
use vellum_engine::{Seat, TurnStep};
use vellum_session::protocol::{Candidate, Status};
use vellum_session::{
    CandidateIndex, Format, Game, OpenDecision, SessionError, SessionId, StartGame, StopsSetting,
};

const SESSION: SessionId = SessionId(1);

/// A game of two human seats under `stops`: seat 0 plays Memnites, which cost nothing, and
/// Islands, and seat 1 plays Swamps.
fn two_humans(stops: StopsSetting) -> StartGame {
    StartGame {
        seed: 3,
        format: Format::CONSTRUCTED,
        decks: vec![
            vec![(20, MEMNITE.to_owned()), (20, ISLAND.to_owned())],
            vec![(40, SWAMP.to_owned())],
        ],
        humans: vec![Seat::P0, Seat::P1],
        agents: Vec::new(),
        stops,
        sideboards: Vec::new(),
        ante: false,
        supplements: Vec::new(),
    }
}

/// Plays on to the next human decision or the end.
fn to_decision(game: &mut Game) {
    while game.next_view().is_some() {}
}

/// The open decision and the seat that decides it, or none once the game is over.
fn open(game: &Game) -> Option<(OpenDecision, Seat)> {
    let open = game.open()?;
    Some((
        open,
        open.decider().expect("a game of humans names each decider"),
    ))
}

/// Answers the open decision with its candidate `index` and plays on to the next one.
fn answer(game: &mut Game, open: OpenDecision, index: u16) {
    game.choose(open.answer(open.id(), CandidateIndex(index)).unwrap());
    to_decision(game);
}

/// The candidate of `seat`'s open decision that casts a spell, if it has one.
fn cast_candidate(game: &mut Game, seat: Seat) -> Option<u16> {
    let Status::Deciding { decision } = game.view_for(seat).status else {
        return None;
    };
    (decision.candidates.iter())
        .position(|c| matches!(c.option, Candidate::Cast { .. }))
        .map(|i| u16::try_from(i).unwrap())
}

/// Seat 1 takes full control while seat 0 keeps the smart stops: seat 1 is asked in upkeeps,
/// seat 0 never is, and each seat's view shows its own setting. When seat 1 passes on from
/// its priority over seat 0's Memnite, seat 0 is asked again in that main phase, and seat 1's
/// pass on still holds: it is not asked again until its next stop, the end step.
#[test]
fn two_human_seats_keep_their_own_stops_and_pass_on() {
    let mut game = Game::new(&CARDS, &two_humans(StopsSetting::SMART), SESSION).unwrap();
    to_decision(&mut game);
    while let Some((decision, seat)) = open(&game)
        && seat != Seat::P1
    {
        answer(&mut game, decision, 0);
    }
    game.set_stops_as(Seat::P1, StopsSetting::EXACT).unwrap();
    assert_eq!(game.view_for(Seat::P1).stops, StopsSetting::EXACT);
    assert_eq!(game.view_for(Seat::P0).stops, StopsSetting::SMART);

    // Each decision after the change: who decided it, in which turn and step.
    let mut asked: Vec<(Seat, u16, TurnStep)> = Vec::new();
    let mut cast = false;
    // The turn seat 1 passed on in, and the decisions asked before it did.
    let mut passed_on: Option<(u16, usize)> = None;
    while let Some((decision, seat)) = open(&game) {
        let turn = game.state().turn();
        let (number, step) = (turn.number(), turn.step());
        if passed_on.is_some_and(|(at, _)| number > at + 2) {
            break;
        }
        asked.push((seat, number, step));
        if seat == Seat::P0
            && !cast
            && number > 0
            && step == TurnStep::PrecombatMain
            && let Some(index) = cast_candidate(&mut game, seat)
        {
            cast = true;
            answer(&mut game, decision, index);
            continue;
        }
        if seat == Seat::P1
            && cast
            && passed_on.is_none()
            && let Ok(pass) = decision.pass_on(decision.id())
        {
            passed_on = Some((number, asked.len()));
            game.pass_on(pass);
            to_decision(&mut game);
            continue;
        }
        answer(&mut game, decision, 0);
    }
    let (turn, from) = passed_on.expect("seat 1 passed on over the Memnite");
    let upkeep = |&&(_, n, step): &&(Seat, u16, TurnStep)| n > 0 && step == TurnStep::Upkeep;
    assert!(
        asked.iter().filter(upkeep).any(|(s, ..)| *s == Seat::P1),
        "seat 1, in full control, is asked in an upkeep"
    );
    assert!(
        !asked.iter().filter(upkeep).any(|(s, ..)| *s == Seat::P0),
        "seat 0, under the smart stops, is never asked in an upkeep"
    );
    let after = &asked[from..];
    assert!(
        after
            .iter()
            .any(|&(s, n, step)| s == Seat::P0 && n == turn && step == TurnStep::PrecombatMain),
        "seat 0 is asked again in the main phase seat 1 passed on in"
    );
    let next = after
        .iter()
        .find(|(s, ..)| *s == Seat::P1)
        .expect("seat 1 is asked again");
    assert_eq!(
        (next.1, next.2),
        (turn, TurnStep::End),
        "seat 1's pass on lasts to its next stop, though seat 0 was asked meanwhile"
    );
}

/// In a game of two humans each in full control, a seat may take back its own latest answer,
/// but never one that the other seat has answered a decision after.
#[test]
fn a_seat_cannot_undo_past_another_humans_answer() {
    let mut game = Game::new(&CARDS, &two_humans(StopsSetting::EXACT), SESSION).unwrap();
    to_decision(&mut game);
    let mut last: Option<Seat> = None;
    let (mut refused, mut undone) = (0, 0);
    for _ in 0..200 {
        let Some((decision, seat)) = open(&game) else {
            break;
        };
        match last {
            Some(previous) if previous != seat => {
                assert_eq!(
                    decision.undo(decision.id()),
                    Err(SessionError::NothingToUndo),
                    "seat {seat:?} may not take back seat {previous:?}'s answer"
                );
                refused += 1;
            }
            Some(_) if undone == 0 => {
                decision.undo(decision.id()).unwrap();
                let view = game.undo().unwrap();
                assert!(view.undone);
                let (_, again) = open(&game).unwrap();
                assert_eq!(again, seat, "the decision asked again is the same seat's");
                undone += 1;
                last = None;
                continue;
            }
            _ => {}
        }
        answer(&mut game, decision, 0);
        last = Some(seat);
    }
    assert!(refused > 10, "the seats took turns answering");
    assert_eq!(
        undone, 1,
        "a seat answered twice in a row and took one back"
    );
}
