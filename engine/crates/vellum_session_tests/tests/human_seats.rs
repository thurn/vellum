//! Games of several human seats in one session (`StartGame::humans`): the first seat's views
//! go to the sessions' callback and each other human seat's to `Sessions::set_seat_views`.
//! Each seat is shown only its own view, and each command acts only for the seat that
//! decides: an answer from another seat is refused.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use vellum_cards::CARDS;
use vellum_cards::names::{ISLAND, SWAMP};
use vellum_engine::Seat;
use vellum_session::ipc::ChooseRequest;
use vellum_session::protocol::{GameEvent, LossReason, Side, Status, ZoneName};
use vellum_session::replay::Entry;
use vellum_session::{
    CandidateIndex, DecisionId, Format, Game, GameUpdate, PlayerView, ReplayFile, SessionError,
    Sessions, StartGame, StopsSetting, start_commander,
};

/// The views each human seat was sent, from the sessions' callback (the first seat's) and
/// from the seat views (every other's).
struct Seats {
    humans: Vec<Seat>,
    local: Receiver<GameUpdate>,
    others: Receiver<(Seat, GameUpdate)>,
    /// Each human seat's views so far, in the order of `humans`.
    views: Vec<Vec<PlayerView>>,
    /// The names of the cards each human seat's deck and sideboard hold, in the order of
    /// `humans`.
    cards: Vec<BTreeSet<String>>,
    /// The names of the cards each human seat has been shown outside every hand and library,
    /// in the order of `humans`: a card that went from there to a hand stays known.
    public: Vec<BTreeSet<String>>,
    /// The cards each human seat has been shown revealed, by slot, in the order of `humans`.
    revealed: Vec<BTreeSet<u64>>,
}

impl Seats {
    /// Starts `start` on the calling thread of new sessions, with its human seats' views kept.
    fn start(start: &StartGame) -> (Sessions, Seats) {
        let (sessions, mut seats) = Seats::new(start, None);
        sessions.start_game(start, None).unwrap();
        seats.take();
        (sessions, seats)
    }

    /// Resumes the newest unfinished game saved in `replays`, which `start` began, on the
    /// calling thread of new sessions, with its human seats' views kept.
    fn resume(start: &StartGame, replays: &Path) -> (Sessions, Seats) {
        let (sessions, mut seats) = Seats::new(start, Some(replays.to_owned()));
        assert!(
            sessions.resume_latest().session.is_some(),
            "the game resumes"
        );
        seats.take();
        (sessions, seats)
    }

    /// New sessions saving games in `replays`, if given, that keep the views of `start`'s
    /// human seats, before any game begins.
    fn new(start: &StartGame, replays: Option<PathBuf>) -> (Sessions, Seats) {
        let (sent, local) = channel();
        let (sent_other, others) = channel();
        let sessions =
            Sessions::new(&CARDS, replays, move |u| sent.send(u).unwrap()).on_calling_thread();
        sessions.set_seat_views(Box::new(move |seat, u| sent_other.send((seat, u)).unwrap()));
        let cards = (start.humans.iter())
            .map(|seat| {
                let deck = &start.decks[seat.index()];
                let sideboard = start.sideboards.get(seat.index()).into_iter().flatten();
                deck.iter()
                    .chain(sideboard)
                    .map(|(_, name)| name.clone())
                    .collect()
            })
            .collect();
        let seats = Seats {
            humans: start.humans.clone(),
            local,
            others,
            views: vec![Vec::new(); start.humans.len()],
            public: vec![BTreeSet::new(); start.humans.len()],
            revealed: vec![BTreeSet::new(); start.humans.len()],
            cards,
        };
        (sessions, seats)
    }

    /// Takes the views sent since the last call, checking that each went to a human seat and
    /// shows only what that seat may see.
    fn take(&mut self) {
        let local = self.local.try_iter().map(|u| (self.humans[0], u));
        let sent: Vec<(Seat, GameUpdate)> = local.chain(self.others.try_iter()).collect();
        for (seat, update) in sent {
            let at = (self.humans.iter())
                .position(|&s| s == seat)
                .unwrap_or_else(|| panic!("seat {seat:?} plays no human, yet was sent a view"));
            self.check_hidden(at, &update.view);
            self.views[at].push(update.view);
        }
    }

    /// Checks that `view`, sent to the human seat at `at` in `humans`, names no card in another
    /// player's hand or library that the seat was not shown in a public zone or revealed first,
    /// and that every card in its own hand comes from its own deck.
    fn check_hidden(&mut self, at: usize, view: &PlayerView) {
        let hidden = |zone: ZoneName| matches!(zone, ZoneName::Hand | ZoneName::Library);
        for object in view.objects.iter().filter(|o| !hidden(o.zone)) {
            self.public[at].extend(object.name.clone());
        }
        for event in &view.events {
            if let GameEvent::Reveal { slot, .. } = event {
                self.revealed[at].insert(u64::from(slot.0));
            }
        }
        for object in &view.objects {
            let Some(name) = &object.name else { continue };
            match object.zone {
                ZoneName::Hand if object.owner == Side::YOU => assert!(
                    self.cards[at].contains(name),
                    "seat {:?} sees {name} in its hand, which is not its deck's",
                    self.humans[at]
                ),
                ZoneName::Hand | ZoneName::Library
                    if object.owner != Side::YOU
                        && !self.public[at].contains(name)
                        && !self.revealed[at].contains(&u64::from(object.slot.0)) =>
                {
                    panic!(
                        "seat {:?} sees {name} in the {:?} of side {:?}",
                        self.humans[at], object.zone, object.owner
                    )
                }
                _ => {}
            }
        }
    }

    /// The human seat whose open decision the latest views show, with its id: exactly one
    /// seat's latest view is deciding while the game waits on a human. None once the game is
    /// over.
    fn decider(&self) -> Option<(Seat, DecisionId)> {
        let mut deciding = (self.humans.iter().zip(&self.views)).filter_map(|(&seat, views)| {
            match &views.last()?.status {
                Status::Deciding { decision } => Some((seat, decision.id)),
                _ => None,
            }
        });
        let decider = deciding.next();
        assert!(
            deciding.next().is_none(),
            "one human seat decides at a time"
        );
        decider
    }

    fn over(&self) -> bool {
        (self.views.iter())
            .any(|views| matches!(views.last().map(|v| &v.status), Some(Status::Over { .. })))
    }
}

fn answer(decision: DecisionId) -> ChooseRequest {
    ChooseRequest {
        decision,
        index: CandidateIndex(0),
        continuation: None,
    }
}

/// Answers up to `answers` decisions of the human seats, each with its first candidate, and
/// returns how many it answered. Each is first sent from every other human seat, which is
/// refused, and then from the seat that decides it.
fn play(sessions: &Sessions, seats: &mut Seats, answers: usize) -> usize {
    for answered in 0..answers {
        if seats.over() {
            return answered;
        }
        let (decider, id) = seats.decider().expect("a human seat decides");
        for (&other, views) in seats.humans.iter().zip(&seats.views) {
            if other == decider {
                continue;
            }
            assert_eq!(views.last().unwrap().status, Status::WaitingForHuman);
            assert_eq!(
                sessions.choose_as(other, answer(id)),
                Err(SessionError::NotYourDecision {
                    seat: other.get(),
                    decider: decider.get(),
                }),
                "an answer from a seat that does not decide is refused"
            );
            assert!(sessions.pass_on_as(other, id).is_err());
            assert!(sessions.undo_as(other, id).is_err());
        }
        sessions.choose_as(decider, answer(id)).unwrap();
        seats.take();
    }
    answers
}

/// A game of two human seats, Islands against Swamps.
fn islands_and_swamps() -> StartGame {
    StartGame {
        seed: 3,
        format: Format::CONSTRUCTED,
        decks: vec![vec![(10, ISLAND.to_owned())], vec![(11, SWAMP.to_owned())]],
        humans: vec![Seat::P0, Seat::P1],
        agents: Vec::new(),
        stops: StopsSetting::SMART,
        sideboards: Vec::new(),
        ante: false,
    }
}

/// A game of two human seats, Islands against Swamps, plays to its end with each seat
/// answering only its own decisions and shown only its own hand. Both seats were asked
/// something.
#[test]
fn two_human_seats_each_answer_their_own_decisions() {
    let start = islands_and_swamps();
    let (sessions, mut seats) = Seats::start(&start);
    let answered = play(&sessions, &mut seats, 2_000);
    assert!(
        answered < 2_000 && seats.over(),
        "the game ends as a library runs out"
    );
    for (seat, views) in seats.humans.iter().zip(&seats.views) {
        assert!(views.iter().all(|v| v.status != Status::Thinking));
        let decided = (views.iter()).filter(|v| matches!(v.status, Status::Deciding { .. }));
        assert!(decided.count() > 0, "seat {seat:?} was asked something");
        assert!(
            matches!(views.last().unwrap().status, Status::Over { .. }),
            "seat {seat:?} is shown the end"
        );
    }
}

/// A Commander game of four in which seats 0 and 2 are humans and 1 and 3 agents: each human
/// seat answers only its own decisions and sees only its own hand. When seat 2 concedes, the
/// game goes on without it, and seat 0 decides again.
#[test]
fn two_human_seats_at_a_commander_table_of_four() {
    let key = (vellum_protocol::DECKS.iter())
        .find(|choice| choice.format == Some(vellum_protocol::COMMANDER_FORMAT))
        .expect("a Commander deck")
        .key;
    let mut start = start_commander(key, 3, "greedy", 5).unwrap();
    start.humans = vec![Seat::P0, Seat::P2];
    start.agents = StartGame::others(start.seats(), &start.humans, "greedy");
    let (sessions, mut seats) = Seats::start(&start);
    assert_eq!(play(&sessions, &mut seats, 120), 120);
    for (seat, views) in seats.humans.iter().zip(&seats.views) {
        assert!(views.iter().all(|v| v.players.seats.len() == 4));
        assert!(views.iter().any(|v| v.status == Status::Thinking));
        assert!(views.iter().any(|v| v.status == Status::WaitingForHuman));
        let decided = (views.iter()).filter(|v| matches!(v.status, Status::Deciding { .. }));
        assert!(decided.count() > 0, "seat {seat:?} was asked something");
    }

    let id = sessions.current().unwrap().session;
    sessions.concede_as(Seat::P2, id).unwrap();
    seats.take();
    let left = seats.views[1]
        .iter()
        .rev()
        .find_map(|v| v.players.you().left);
    assert_eq!(left, Some(LossReason::Concede), "seat 2 left the game");
    assert!(!seats.over(), "the game goes on without seat 2");
    let (decider, id) = seats.decider().expect("a human seat decides");
    assert_eq!(decider, Seat::P0, "only seat 0 is left to decide");
    assert_eq!(
        sessions.choose_as(Seat::P2, answer(id)),
        Err(SessionError::NotYourDecision {
            seat: 2,
            decider: 0,
        })
    );
}

/// A game of two human seats saved part way through resumes in new sessions with both seats
/// human, each still answering only its own decisions, and plays to its end.
#[test]
fn a_saved_game_of_two_human_seats_resumes_and_plays_to_its_end() {
    let replays = tempfile::tempdir().unwrap();
    let start = islands_and_swamps();
    let (sessions, mut seats) = Seats::new(&start, Some(replays.path().to_owned()));
    sessions.start_game(&start, None).unwrap();
    seats.take();
    assert_eq!(play(&sessions, &mut seats, 12), 12);
    sessions.close();
    drop(sessions);

    let (sessions, mut seats) = Seats::resume(&start, replays.path());
    assert!(
        seats.decider().is_some(),
        "the game resumes at a human's decision"
    );
    let answered = play(&sessions, &mut seats, 2_000);
    assert!(answered < 2_000 && seats.over(), "the resumed game ends");
    for (seat, views) in seats.humans.iter().zip(&seats.views) {
        assert!(
            matches!(views.last().unwrap().status, Status::Over { .. }),
            "seat {seat:?} is shown the end"
        );
    }
}

/// A returning guest asks for their seat back even if the AI never took it.
#[test]
fn a_rejoining_human_leaves_the_next_decision_answerable() {
    const HANG: Duration = Duration::from_secs(120);
    let (send, decisions) = channel();
    let report = move |seat, update: GameUpdate| {
        if let Status::Deciding { decision } = update.view.status {
            send.send((seat, decision.id)).unwrap();
        }
    };
    let local = report.clone();
    let sessions = Sessions::new(&CARDS, None, move |update| local(Seat::P0, update));
    sessions.set_seat_views(Box::new(report));
    let session = sessions.start_game(&islands_and_swamps(), None).unwrap();
    let (seat, first) = decisions.recv_timeout(HANG).unwrap();

    // Queue both commands before play resumes so the request is pending when the
    // game publishes the decision after this answer.
    let pause = sessions.pause(HANG).unwrap();
    sessions.choose_as(seat, answer(first)).unwrap();
    sessions.take_back(Seat::P1, session).unwrap();
    drop(pause);

    let (seat, next) = decisions.recv_timeout(HANG).unwrap();
    assert_ne!(next, first);
    sessions.choose_as(seat, answer(next)).unwrap();
}

/// Seat 1 of a game of two human seats, handed to the agent while its decision waits, is
/// asked nothing more while the agent plays it; taken back, its next decision is its human's
/// again. The saved replay records both and replays to the same end.
#[test]
fn a_human_seat_handed_to_the_agent_and_taken_back_replays() {
    let replays = tempfile::tempdir().unwrap();
    let start = islands_and_swamps();
    let (sessions, mut seats) = Seats::new(&start, Some(replays.path().to_owned()));
    let session = sessions.start_game(&start, None).unwrap();
    seats.take();
    while seats.decider().expect("a human seat decides").0 != Seat::P1 {
        play(&sessions, &mut seats, 1);
    }
    let turn = |seats: &Seats| seats.views[0].last().unwrap().turn.number;
    let handed_at = turn(&seats);
    sessions.hand_to_agent(Seat::P1, session).unwrap();
    seats.take();
    // The agent answers seat 1's decisions, through its next turn: only seat 0 is asked.
    while turn(&seats) < handed_at + 2 {
        let (decider, _) = seats.decider().expect("seat 0 decides");
        assert_eq!(decider, Seat::P0, "the agent answers seat 1's decisions");
        play(&sessions, &mut seats, 1);
    }
    assert_eq!(
        sessions.hand_to_agent(Seat::P2, session),
        Err(SessionError::NotHuman { seat: 2 }),
        "a seat no human plays cannot be handed over"
    );
    sessions.take_back(Seat::P1, session).unwrap();
    seats.take();
    let mut answers = 0;
    while seats.decider().expect("a human seat decides").0 != Seat::P1 {
        play(&sessions, &mut seats, 1);
        answers += 1;
        assert!(answers < 50, "seat 1 decides again once taken back");
    }
    let answered = play(&sessions, &mut seats, 2_000);
    assert!(answered < 2_000 && seats.over(), "the game ends");
    let end = seats.views[0].last().unwrap().status.clone();
    sessions.close();
    drop(sessions);

    let saved = (std::fs::read_dir(replays.path()).unwrap())
        .map(|entry| entry.unwrap().path())
        .find(|path| {
            path.extension().is_some_and(|ext| ext == "json")
                && !vellum_session::is_backup_generation(path)
        })
        .expect("the game was saved");
    let file = ReplayFile::load(&saved, &CARDS).unwrap();
    let handings: Vec<&Entry> = (file.log.iter())
        .filter(|e| matches!(e, Entry::HandToAgent { .. } | Entry::TakeBack { .. }))
        .collect();
    assert_eq!(
        handings,
        [
            &Entry::HandToAgent { seat: 1 },
            &Entry::TakeBack { seat: 1 }
        ]
    );
    let (replayed, view) = Game::from_replay(&CARDS, &file, session).unwrap();
    assert_eq!(view.status, end, "the replay plays back to the same end");
    assert_eq!(replayed.replay().log, file.log);
}

mod matches {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};
    use vellum_protocol::match_play::{MatchPhase, MatchView, MatchWins, SideboardError};
    use vellum_session::ipc::SubmitSideboardRequest;
    use vellum_session::protocol::OutcomeView;

    fn duel() -> StartGame {
        let mut opening = islands_and_swamps();
        for deck in &mut opening.decks {
            deck[0].0 = 60;
        }
        opening.sideboards = vec![vec![(1, ISLAND.to_owned())], vec![(2, SWAMP.to_owned())]];
        opening
    }

    fn info(view: &PlayerView) -> &MatchView {
        view.match_view.as_ref().unwrap()
    }

    fn done(view: &PlayerView) -> SubmitSideboardRequest {
        let state = info(view);
        SubmitSideboardRequest {
            match_id: state.match_id,
            completed_game: state.game_number,
            main: state.sideboard.as_ref().unwrap().opening.main.clone(),
            basic_additions: Vec::new(),
        }
    }

    fn latest(seats: &Seats, viewer: usize) -> &PlayerView {
        seats.views[viewer].last().unwrap()
    }

    fn lock_local(
        sessions: &Sessions,
        seats: &mut Seats,
        first: vellum_session::SessionId,
        mine: &mut SubmitSideboardRequest,
    ) {
        let original = mine.clone();
        mine.main[0].0 += 1;
        let accepted = sessions.submit_sideboard(mine).unwrap();
        assert_eq!(sessions.submit_sideboard(mine).unwrap(), accepted);
        assert_eq!(
            sessions.submit_sideboard(&original),
            Err(SideboardError::AlreadySubmitted)
        );
        seats.take();
        let local = latest(seats, 0);
        let guest = latest(seats, 1);
        assert_eq!(
            info(local).sideboard.as_ref().unwrap().locked.as_ref(),
            Some(&accepted.locked)
        );
        assert!(info(guest).readiness.opponent);
        assert!(!info(guest).readiness.you);
        assert!(info(guest).sideboard.as_ref().unwrap().locked.is_none());
        assert!(guest.events.is_empty() && guest.script.is_none());
        assert_eq!(sessions.current().unwrap().session, first);
        assert_eq!(sessions.resume_latest().session, Some(first));
    }

    #[test]
    fn best_of_three_worker_private_splits_and_two_one() {
        let mut opening = duel();
        opening.humans.reverse();
        let (sessions, mut seats) = Seats::new(&opening, None);
        let (id, first) = sessions.start_match(&opening).unwrap();
        seats.take();
        let (decider, stale) = seats.decider().unwrap();
        assert_eq!(info(latest(&seats, 0)).match_id, id);
        sessions.concede_as(Seat::P0, first).unwrap();
        seats.take();
        let local = latest(&seats, 0);
        let guest = latest(&seats, 1);
        assert_eq!(
            info(local).wins,
            MatchWins {
                you: 1,
                opponent: 0
            }
        );
        assert_eq!(
            info(guest).wins,
            MatchWins {
                you: 0,
                opponent: 1
            }
        );
        assert_eq!(info(local).phase, MatchPhase::Sideboarding);
        assert!(
            matches!(&local.status, Status::Over { outcome } if Some(outcome) == info(local).last_result.as_ref())
        );
        assert_eq!(sessions.current().unwrap().view, *local);
        assert_eq!(
            sessions.choose_as(decider, answer(stale)),
            Err(SessionError::Ended)
        );
        assert_eq!(sessions.concede(first), Err(SessionError::Ended));
        let mut mine = done(local);
        let mut theirs = done(guest);
        assert_eq!(mine.main, opening.decks[1]);
        assert_eq!(theirs.main, opening.decks[0]);
        lock_local(&sessions, &mut seats, first, &mut mine);
        theirs.main[0].0 += 1;
        sessions.submit_sideboard_as(Seat::P0, &theirs).unwrap();
        seats.take();
        let second = sessions.current().unwrap().session;
        assert_ne!(first, second);
        assert_eq!(seats.decider().unwrap().1.session, second);
        let replay = sessions.current_replay().unwrap();
        assert_eq!(replay.decks, [theirs.main.clone(), mine.main]);
        assert_eq!(replay.seed, opening.seed + 1);
        assert_eq!(replay.chooser, Some(Seat::P0.get()));
        assert_eq!(
            sessions.submit_sideboard_as(Seat::P0, &theirs),
            Err(SideboardError::StaleGame)
        );
        assert!(sessions.choose_as(decider, answer(stale)).is_err());
        let playing = info(latest(&seats, 0));
        assert_eq!(
            (playing.match_id, playing.game_number, playing.phase),
            (id, 2, MatchPhase::Playing)
        );
        assert!(matches!(
            playing.last_result,
            Some(OutcomeView::Win {
                winner: Side::YOU,
                ..
            })
        ));
        sessions.concede(second).unwrap();
        seats.take();
        let local = done(latest(&seats, 0));
        let guest = done(latest(&seats, 1));
        assert_eq!(local.main, replay.decks[1]);
        sessions.submit_sideboard_as(Seat::P0, &guest).unwrap();
        sessions.submit_sideboard(&local).unwrap();
        seats.take();
        let third = sessions.current().unwrap().session;
        assert!(third > second);
        sessions.concede_as(Seat::P0, third).unwrap();
        seats.take();
        let end = info(latest(&seats, 0));
        assert_eq!(end.phase, MatchPhase::Finished);
        assert_eq!(end.game_number, 3);
        assert_eq!(
            end.wins,
            MatchWins {
                you: 2,
                opponent: 1
            }
        );
        assert!(end.sideboard.is_none());
        assert!(!sessions.find_latest().unfinished);
        assert_eq!(
            info(latest(&seats, 1)).wins,
            MatchWins {
                you: 1,
                opponent: 2
            }
        );
    }

    #[test]
    fn best_of_three_worker_ai_is_ready_before_the_first_view_of_the_break() {
        let mut opening = duel();
        opening.humans = vec![Seat::P0];
        opening.agents = StartGame::others(2, &opening.humans, "greedy");
        let (sessions, mut seats) = Seats::new(&opening, None);
        let (_, first) = sessions.start_match(&opening).unwrap();
        sessions.concede(first).unwrap();
        seats.take();
        let view = latest(&seats, 0);
        let state = info(view);
        assert!(state.readiness.opponent && !state.readiness.you);
        let request = done(view);
        assert_eq!(
            sessions.submit_sideboard_as(Seat::P1, &request),
            Err(SideboardError::Unavailable)
        );
        sessions.submit_sideboard(&request).unwrap();
        seats.take();
        let second = seats.decider().unwrap().1.session;
        assert_ne!(first, second);
        sessions.concede(second).unwrap();
        seats.take();
        let end = info(latest(&seats, 0));
        assert_eq!(end.phase, MatchPhase::Finished);
        assert_eq!(
            end.wins,
            MatchWins {
                you: 0,
                opponent: 2
            }
        );
        assert!(end.sideboard.is_none());
        assert!(!sessions.find_latest().unfinished);
    }

    #[test]
    fn best_of_three_save_checks_the_guest_lock_before_the_next_deal() {
        let dir = tempfile::tempdir().unwrap();
        let opening = duel();
        let (sessions, mut seats) = Seats::new(&opening, Some(dir.path().to_owned()));
        let (_, first) = sessions.start_match(&opening).unwrap();
        sessions.concede(first).unwrap();
        seats.take();
        let mine = done(latest(&seats, 0));
        let mut guest = done(latest(&seats, 1));
        guest.main[0].0 += 1;
        let lock = sessions.submit_sideboard_as(Seat::P1, &guest).unwrap();
        sessions.close();

        // An extra copy in the saved remainder must not become part of the next deal.
        let save = sessions.saves().pop().unwrap();
        let record = save.path.with_extension("match.record");
        let bytes = std::fs::read(&record).unwrap();
        let mut bad: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        bad["state"]["submitted"][1]["sideboard"][0][0] = 2.into();
        std::fs::write(&record, bad.to_string()).unwrap();
        assert!(sessions.resume_save(&save.name).is_err());
        assert!(sessions.current().is_none());
        std::fs::write(&record, bytes).unwrap();

        let (sessions, seats) = Seats::resume(&opening, dir.path());
        let local = info(latest(&seats, 0));
        assert!(local.readiness.opponent);
        assert!(local.sideboard.as_ref().unwrap().locked.is_none());
        let other = info(latest(&seats, 1));
        assert_eq!(
            other.sideboard.as_ref().unwrap().locked.as_ref(),
            Some(&lock.locked)
        );
        assert_eq!(
            sessions.submit_sideboard_as(Seat::P1, &guest).unwrap(),
            lock
        );
        let mut invalid = mine.clone();
        invalid.main[0].0 += 2;
        assert!(sessions.submit_sideboard(&invalid).is_err());
        assert_eq!(sessions.current().unwrap().session, first);
        sessions.submit_sideboard(&mine).unwrap();
        let replay = sessions.current_replay().unwrap();
        assert_eq!(replay.decks[1], guest.main);
        assert_eq!(replay.sideboards[1], lock.locked.sideboard);
        assert_eq!(info(&sessions.current().unwrap().view).wins.opponent, 1);
        sessions.close();
    }

    #[test]
    fn best_of_three_worker_failed_launch_preserves_the_first_lock() {
        let opening = duel();
        let (sessions, mut seats) = Seats::new(&opening, None);
        let fail = AtomicBool::new(true);
        let sessions = sessions.with_match_checkpoint(move |state, _, _| {
            if state.game_number == 2 && fail.swap(false, Ordering::Relaxed) {
                return Err(SessionError::Ended);
            }
            Ok(())
        });
        let (_, first) = sessions.start_match(&opening).unwrap();
        sessions.concede(first).unwrap();
        seats.take();
        let mine = done(latest(&seats, 0));
        let theirs = done(latest(&seats, 1));
        sessions.submit_sideboard(&mine).unwrap();
        let locked = sessions.current().unwrap();
        assert_eq!(
            sessions.submit_sideboard_as(Seat::P1, &theirs),
            Err(SideboardError::Session {
                error: SessionError::Ended
            })
        );
        assert_eq!(sessions.current().unwrap().view, locked.view);
        sessions.submit_sideboard_as(Seat::P1, &theirs).unwrap();
        assert_eq!(info(&sessions.current().unwrap().view).game_number, 2);
    }

    #[test]
    fn best_of_three_worker_abandon_and_exit_never_score() {
        let opening = duel();
        let (sessions, _seats) = Seats::new(&opening, None);
        let (send, records) = channel();
        let sessions = sessions.with_match_checkpoint(move |state, _, abandoned| {
            send.send((state.wins, abandoned)).unwrap();
            Ok(())
        });
        let (_, game) = sessions.start_match(&opening).unwrap();
        sessions.abandon(Duration::from_secs(1));
        assert!(sessions.current().is_none());
        assert!(sessions.concede(game).is_err());
        sessions.start_match(&opening).unwrap();
        sessions.close();
        assert_eq!(
            records.try_iter().collect::<Vec<_>>(),
            [([0, 0], false), ([0, 0], true), ([0, 0], false)]
        );
    }
    #[test]
    fn best_of_three_worker_concurrent_done_launches_once_and_abandon_ends_the_break() {
        let opening = duel();
        let (send, views) = channel();
        let (guest_send, guest_views) = channel();
        let sessions = Sessions::new(&CARDS, None, move |u| send.send(u).unwrap());
        sessions.set_seat_views(Box::new(move |_, u| guest_send.send(u).unwrap()));
        let (_, first) = sessions.start_match(&opening).unwrap();
        let receive = |rx: &Receiver<GameUpdate>, phase| loop {
            let update = rx.recv_timeout(Duration::from_secs(30)).unwrap();
            if info(&update.view).phase == phase {
                break update;
            }
        };
        sessions.concede(first).unwrap();
        let local = done(&receive(&views, MatchPhase::Sideboarding).view);
        let guest = done(&receive(&guest_views, MatchPhase::Sideboarding).view);
        std::thread::scope(|scope| {
            let other = scope.spawn(|| sessions.submit_sideboard_as(Seat::P1, &guest));
            sessions.submit_sideboard(&local).unwrap();
            other.join().unwrap().unwrap();
        });
        let next = receive(&views, MatchPhase::Playing);
        assert_eq!(info(&next.view).game_number, 2);
        assert_eq!(
            sessions.submit_sideboard(&local),
            Err(SideboardError::StaleGame)
        );
        sessions.concede(next.session).unwrap();
        let editor = receive(&views, MatchPhase::Finished);
        assert_eq!(
            info(&editor.view).wins,
            MatchWins {
                you: 0,
                opponent: 2
            }
        );
        let (_, replacement) = sessions.start_match(&opening).unwrap();
        sessions.concede(replacement).unwrap();
        let pending = done(&receive(&views, MatchPhase::Sideboarding).view);
        assert_eq!(
            sessions.submit_sideboard(&local),
            Err(SideboardError::StaleMatch)
        );
        sessions.abandon(Duration::from_secs(1));
        assert!(sessions.current().is_none());
        assert!(sessions.submit_sideboard(&pending).is_err());
        sessions.close();
    }

    #[test]
    fn best_of_three_rejoin_expiry_fills_the_deficit_and_keeps_the_locked_gain() {
        use std::sync::Arc;
        use std::time::{Duration, Instant};
        use vellum_cards::names::PLAINS;

        let mut opening = duel();
        opening.ante = true;
        opening.sideboards.clear();
        let (sessions, mut seats) = Seats::new(&opening, None);
        let start = Instant::now();
        let expired = Arc::new(AtomicBool::new(false));
        let clock = Arc::clone(&expired);
        let sessions = sessions.with_sideboard_clock(move |_| {
            Some(if clock.load(Ordering::SeqCst) {
                start + Duration::from_secs(140)
            } else {
                start
            })
        });
        let (_, game) = sessions.start_match(&opening).unwrap();
        seats.take();
        play(&sessions, &mut seats, 3);
        sessions.concede(game).unwrap();
        seats.take();
        let mut guest = done(latest(&seats, 1));
        guest.main.push((1, ISLAND.to_owned()));
        let locked = sessions.submit_sideboard_as(Seat::P1, &guest).unwrap();
        expired.store(true, Ordering::SeqCst);
        sessions.tick_sideboard().unwrap();
        sessions.tick_sideboard().unwrap();
        let replay = sessions.current_replay().unwrap();
        assert_eq!(info(&sessions.current().unwrap().view).game_number, 2);
        assert_eq!(replay.decks[1], locked.locked.main);
        // No colored mana symbols, so the first basic wins the tie.
        assert!(replay.decks[0].contains(&(1, PLAINS.to_owned())));
        assert!(replay.decks[0].contains(&(59, ISLAND.to_owned())));
    }

    #[test]
    fn best_of_three_worker_settles_ante_before_showing_the_editor() {
        use vellum_protocol::match_play::MatchChange;

        let mut opening = duel();
        opening.ante = true;
        opening.sideboards.clear();
        let (sessions, mut seats) = Seats::new(&opening, None);
        let (_, game) = sessions.start_match(&opening).unwrap();
        seats.take();
        play(&sessions, &mut seats, 3);
        sessions.concede(game).unwrap();
        seats.take();
        let local = latest(&seats, 0);
        let guest = latest(&seats, 1);
        let lost = info(local).sideboard.as_ref().unwrap();
        assert_eq!(lost.constraints.basic_land_deficit, 1);
        assert_eq!(lost.opening.main, [(59, ISLAND.to_owned())]);
        assert_eq!(
            info(guest).sideboard.as_ref().unwrap().opening.sideboard,
            [(1, ISLAND.to_owned())]
        );
        let mut mine = done(local);
        let theirs = done(guest);
        assert_eq!(
            sessions.submit_sideboard(&mine),
            Err(SideboardError::InvalidBasicLands { required: 1 })
        );
        mine.basic_additions = vec![(1, ISLAND.to_owned())];
        mine.main[0].0 += 1;
        sessions.submit_sideboard(&mine).unwrap();
        seats.take();
        assert!(
            matches!(info(latest(&seats, 0)).changes.last(), Some(MatchChange::BasicLandsAdded { cards, .. }) if *cards == mine.basic_additions)
        );
        assert!(matches!(
            &info(latest(&seats, 1)).changes[..],
            [MatchChange::OwnershipTransfer { .. }]
        ));
        sessions.submit_sideboard_as(Seat::P1, &theirs).unwrap();
        let replay = sessions.current_replay().unwrap();
        assert!(replay.ante);
        assert_eq!(replay.decks[0], opening.decks[0]);
    }
}
