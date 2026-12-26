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
