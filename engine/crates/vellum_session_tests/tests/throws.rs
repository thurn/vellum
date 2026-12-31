//! A person's throw of a card, from the prompt to the board: the click's release decides which
//! cards are touched, and undoing, saving and handing the seat to an agent treat it as they
//! treat any other answer.

use std::collections::BTreeSet;

use vellum_card::prompt::Purpose;
use vellum_card::throw::{Mat, Release, land, touched};
use vellum_cards::CARDS;
use vellum_cards::names::{CHAOS_ORB, GRIZZLY_BEARS, ISLAND, PLAINS};
use vellum_engine::edit::Edit;
use vellum_engine::{Seat, SlotId as _, TurnStep, Zone};
use vellum_search::Budget;
use vellum_session::prompt::{Click, ClickReply, ClickRequest, PromptView, ShapeBody};
use vellum_session::protocol::{Candidate, DecisionView, ObjectId, Side};
use vellum_session::replay::Entry;
use vellum_session::script::{Act, Subject};
use vellum_session::{
    CandidateIndex, DecisionId, Format, Game, PlayerView, SessionError, SessionId, StartGame,
    Status, StopsSetting, migrate,
};

const SESSION: SessionId = SessionId(1);

/// Lands in the middle of the mat after one turn. On a mat of two cards that is across both.
const MIDDLE: Release = Release {
    x: 0,
    y: 7500,
    vx: 0,
    vy: -500,
    yaw: 0,
};

/// Seat 0 has a Chaos Orb whose ability is resolving, and is asked to throw it.
struct Throwing {
    game: Game,
    /// Each throw that the script of seat 0, and of seat 1, has told.
    told: [Vec<Act>; 2],
    view: PlayerView,
}

/// A mat of seat 1's permanents: two Grizzly Bears before four Islands.
const SIX: &[&str] = &[ISLAND, GRIZZLY_BEARS, ISLAND, ISLAND, GRIZZLY_BEARS, ISLAND];

impl Throwing {
    /// Plays a game of `humans` to the throw at seat 1's permanents, `theirs`.
    fn at(humans: &[Seat], theirs: &[&str]) -> Throwing {
        let deck = |cards: &[(u8, &str)]| {
            (cards.iter())
                .map(|&(n, name)| (n, name.to_owned()))
                .collect::<Vec<_>>()
        };
        let start = StartGame {
            seed: 5,
            format: Format::CONSTRUCTED,
            decks: vec![
                deck(&[(40, PLAINS), (4, CHAOS_ORB)]),
                deck(&[(40, ISLAND), (12, GRIZZLY_BEARS)]),
            ],
            humans: humans.to_vec(),
            agents: StartGame::others(2, humans, "random"),
            stops: StopsSetting::SMART,
            sideboards: Vec::new(),
            ante: false,
            supplements: Vec::new(),
        };
        let budget = Budget {
            iterations: 8,
            trees: 1,
            parallel: false,
        };
        let mut game = Game::with_budget(&CARDS, &start, SESSION, budget).unwrap();
        let view = game.next_view().unwrap();
        let mut play = Throwing {
            game,
            told: Default::default(),
            view,
        };
        play.watch();
        play.pass_until(|play| {
            let turn = play.game.state().turn();
            (turn.step(), turn.active()) == (TurnStep::PrecombatMain, Seat::P0)
                && play.decider() == Seat::P0
        });
        for name in [CHAOS_ORB, PLAINS] {
            play.put(Seat::P0, name);
        }
        for name in theirs {
            play.put(Seat::P1, name);
        }
        // The game asks the priority again with the Orb in play.
        play.watch();
        play.pass_until(|play| {
            play.decider() == Seat::P0 && play.offers(|c| matches!(c, Candidate::Activate { .. }))
        });
        play.choose(|c| matches!(c, Candidate::Activate { .. }));
        play.pass_until(|play| {
            play.decider() == Seat::P0 && play.decision().prompt.purpose == Purpose::ChoosePlayer
        });
        play.choose(|c| matches!(c, Candidate::Player { player } if *player != Side::YOU));
        assert_eq!(play.decision().prompt.purpose, Purpose::Throw);
        play
    }

    /// Moves a card `name` of `seat`'s library onto the battlefield.
    fn put(&mut self, seat: Seat, name: &str) {
        let state = self.game.state();
        let slot = (state.library(seat).iter().copied())
            .find(|&slot| state.definition_name(self.game.table(), slot) == name)
            .expect("a card left in the library");
        let edit = Edit::Move {
            object: slot.to().unwrap(),
            zone: Zone::Battlefield,
            position: None,
        };
        self.game.edit(edit, false).unwrap();
    }

    /// Plays on to the next decision of a human or the end, keeping the throws each seat's
    /// script tells.
    fn watch(&mut self) {
        while let Some(view) = self.game.next_view() {
            let other = self.game.view_for(Seat::P1);
            for (told, view) in self.told.iter_mut().zip([&view, &other]) {
                let steps = view
                    .script
                    .iter()
                    .flat_map(|script| script.beats.iter().flatten());
                told.extend(
                    steps
                        .map(|step| step.act.clone())
                        .filter(|act| matches!(act, Act::Throw { .. })),
                );
            }
            self.view = view;
        }
        if self.game.open().is_some() {
            self.view = self.game.view_for(self.decider());
        }
    }

    fn decider(&self) -> Seat {
        self.game.open().unwrap().decider().unwrap()
    }

    fn decision(&self) -> &DecisionView {
        let Status::Deciding { decision } = &self.view.status else {
            panic!("no decision is open: {:?}", self.view.status);
        };
        decision
    }

    fn prompt(&self) -> &PromptView {
        &self.decision().prompt
    }

    fn offers(&self, wanted: impl Fn(&Candidate) -> bool) -> bool {
        self.decision().candidates.iter().any(|c| wanted(&c.option))
    }

    fn choose(&mut self, wanted: impl Fn(&Candidate) -> bool) {
        let decision = self.decision();
        let index = (decision.candidates.iter())
            .position(|c| wanted(&c.option))
            .unwrap();
        let index = CandidateIndex(u16::try_from(index).unwrap());
        let answer = self.game.answer(decision.id, index).unwrap();
        self.game.choose(answer);
        self.watch();
    }

    /// Takes the first candidate of each decision, a priority's pass, until `ready`.
    fn pass_until(&mut self, ready: impl Fn(&Throwing) -> bool) {
        for _ in 0..50 {
            if ready(self) {
                return;
            }
            self.choose(|_| true);
        }
        panic!("never asked: {:?}", self.decision());
    }

    /// The permanents on the mat, with its grid.
    fn mat(&self) -> (Vec<ObjectId>, Mat) {
        let ShapeBody::Throw { mat, columns, .. } = &self.prompt().body else {
            panic!("no mat: {}", self.prompt());
        };
        let cards = u16::try_from(mat.len()).unwrap();
        (
            mat.clone(),
            Mat {
                cards,
                columns: *columns,
            },
        )
    }

    fn sway(&self) -> u32 {
        let ShapeBody::Throw { sway, .. } = self.prompt().body else {
            panic!("no mat: {}", self.prompt());
        };
        sway
    }

    fn practice(&self) -> Option<u8> {
        let ShapeBody::Throw { practice, .. } = self.prompt().body else {
            panic!("no mat: {}", self.prompt());
        };
        practice
    }

    fn throw(&mut self, release: Release) {
        let request = click(self.decision().id, self.prompt().revision, release);
        assert_eq!(self.game.click(request), Ok(ClickReply::Answered));
        self.watch();
    }

    /// The permanents of `mat` that have left the battlefield.
    fn gone(&self, mat: &[ObjectId]) -> BTreeSet<ObjectId> {
        let there: BTreeSet<ObjectId> = (self.game.state().battlefield().iter())
            .map(|slot| ObjectId(slot.num()))
            .collect();
        (mat.iter().copied())
            .filter(|slot| !there.contains(slot))
            .collect()
    }

    fn orb_in_play(&self) -> bool {
        let state = self.game.state();
        (state.battlefield().iter())
            .any(|&slot| state.definition_name(self.game.table(), slot) == CHAOS_ORB)
    }

    /// Each release the game's record holds, in order.
    fn recorded(&self) -> Vec<Release> {
        (self.game.replay().log.iter())
            .filter_map(|entry| match entry {
                Entry::Throw { release, .. } => Some(*release),
                _ => None,
            })
            .collect()
    }

    /// The game saved, loaded and replayed.
    fn reloaded(&self) -> Game {
        let bytes = self.game.replay().to_bytes().unwrap();
        let saved = migrate::to_current(serde_json::from_slice(&bytes).unwrap(), &CARDS).unwrap();
        Game::replay_exactly(&CARDS, &saved, SESSION).unwrap().0
    }
}

fn click(decision: DecisionId, revision: u32, release: Release) -> ClickRequest {
    ClickRequest {
        decision,
        revision,
        click: Click::Throw { release },
    }
}

/// The cards of `mat` that a card released as `release` touches.
fn hit(cards: &[ObjectId], mat: Mat, release: Release) -> BTreeSet<ObjectId> {
    touched(&mat, &land(release.clamped(&mat)))
        .map(|cell| cards[usize::from(cell)])
        .collect()
}

#[test]
fn a_release_destroys_the_cards_it_lands_on_and_every_seat_sees_it() {
    let mut play = Throwing::at(&[Seat::P0], SIX);
    let (cards, mat) = play.mat();
    let name = |slot: &ObjectId| play.view.objects.iter().find(|o| o.slot == *slot).unwrap();
    let names: Vec<_> = (cards.iter())
        .map(|slot| name(slot).name.clone().unwrap())
        .collect();
    assert_eq!(
        names,
        [GRIZZLY_BEARS, GRIZZLY_BEARS, ISLAND, ISLAND, ISLAND, ISLAND],
        "creatures lie before lands"
    );
    assert_eq!(mat.columns, 5);
    let orb = play.decision().source.expect("the card to throw");
    // Turned sideways over the gap between two cards of the first row.
    let release = Release {
        x: -7000,
        y: 3000,
        vy: -550,
        yaw: 40_000,
        ..MIDDLE
    };
    let hits = hit(&cards, mat, release);
    assert!((1..6).contains(&hits.len()), "some and not all: {hits:?}");
    play.throw(release);
    assert_eq!(play.gone(&cards), hits);
    assert!(!play.orb_in_play());
    assert_eq!(play.recorded(), [release]);
    for told in &play.told {
        let [
            Act::Throw {
                object,
                mat,
                release: shown,
            },
        ] = told.as_slice()
        else {
            panic!("one throw is told: {told:?}");
        };
        assert_eq!((object.slot, mat, *shown), (orb, &cards, release));
    }
}

/// The throw comes before what it destroys, and names the ability that has the card thrown.
#[test]
fn a_script_throws_the_card_before_it_destroys_any() {
    let mut play = Throwing::at(&[Seat::P0], &[ISLAND]);
    let request = click(play.decision().id, play.prompt().revision, MIDDLE);
    play.game.click(request).unwrap();
    let view = play.game.next_view().unwrap();
    let steps: Vec<_> = view
        .script
        .iter()
        .flat_map(|s| s.beats.iter().flatten())
        .collect();
    let throw = (steps.iter())
        .position(|step| matches!(step.act, Act::Throw { .. }))
        .expect("a throw");
    assert!(matches!(steps[throw].cause, Some(Subject::Ability { .. })));
    let leaves = (steps.iter())
        .position(|step| matches!(&step.act, Act::Fly { .. } | Act::Vanish { .. }))
        .expect("a card destroyed");
    assert!(throw < leaves, "{}", view.script.as_ref().unwrap());
}

/// A mat of one card has nothing to pick, so its prompt opens at the aim.
#[test]
fn one_card_is_thrown_at_by_one_click() {
    let mut play = Throwing::at(&[Seat::P0], &[ISLAND]);
    let (cards, mat) = play.mat();
    assert_eq!((cards.len(), mat.columns), (1, 1));
    play.throw(MIDDLE);
    assert_eq!(play.gone(&cards).len(), 1);
    assert_eq!(play.recorded(), [MIDDLE]);
}

#[test]
fn a_release_far_out_of_bounds_is_clamped() {
    let mut play = Throwing::at(&[Seat::P0], SIX);
    let (cards, mat) = play.mat();
    let far = Release {
        x: i32::MAX,
        y: i32::MIN,
        vx: i32::MIN,
        vy: 0,
        yaw: i32::MAX,
    };
    let hits = hit(&cards, mat, far);
    play.throw(far);
    assert_eq!(play.recorded(), [far.clamped(&mat)]);
    assert_ne!(play.recorded(), [far]);
    assert_eq!(play.gone(&cards), hits);
}

#[test]
fn a_stale_click_throws_nothing() {
    let mut play = Throwing::at(&[Seat::P0], SIX);
    let (cards, _) = play.mat();
    let (id, revision) = (play.decision().id, play.prompt().revision);
    assert!(matches!(
        play.game.click(click(id, revision + 1, MIDDLE)),
        Err(SessionError::StalePrompt { .. })
    ));
    let earlier = DecisionId {
        seq: id.seq - 1,
        ..id
    };
    assert!(matches!(
        play.game.click(click(earlier, revision, MIDDLE)),
        Err(SessionError::StaleDecision { .. })
    ));
    assert_eq!(play.recorded(), []);
    assert!(play.gone(&cards).is_empty() && play.orb_in_play());
}

#[test]
fn a_saved_throw_loads_to_the_same_board() {
    let mut play = Throwing::at(&[Seat::P0], SIX);
    play.throw(MIDDLE);
    assert_eq!(play.reloaded().state_hash(), play.game.state_hash());
}

/// One undo takes back both of the throw's picks and the release with them.
#[test]
fn a_throw_after_an_undo_uses_its_own_release() {
    let mut play = Throwing::at(&[Seat::P0], SIX);
    let (cards, mat) = play.mat();
    let sway = play.sway();
    play.throw(MIDDLE);
    let first = play.gone(&cards);
    play.view = play.game.undo().unwrap();
    assert_eq!(play.mat().0, cards, "the same throw is asked again");
    assert!(play.gone(&cards).is_empty() && play.orb_in_play());
    assert_ne!(play.sway(), sway);
    let second = Release {
        x: 14_600,
        ..MIDDLE
    };
    let hits = hit(&cards, mat, second);
    assert_ne!(hits, first);
    play.throw(second);
    assert_eq!(play.gone(&cards), hits);
    assert_eq!(play.recorded(), [MIDDLE, second]);
    assert_eq!(play.reloaded().state_hash(), play.game.state_hash());
}

#[test]
fn an_agent_given_the_seat_finishes_the_throw() {
    let mut play = Throwing::at(&[Seat::P0], SIX);
    play.game.hand_to_agent(Seat::P0).unwrap();
    for _ in 0..4 {
        if play.recorded().is_empty() {
            play.game.next_view().unwrap();
        }
    }
    assert_eq!(play.recorded().len(), 1);
    assert!(!play.orb_in_play());
}

/// "Choose for me" answers the whole prompt, and one undo takes it back.
#[test]
fn an_agent_asked_for_one_answer_throws() {
    let mut play = Throwing::at(&[Seat::P0], SIX);
    let budget = Budget {
        iterations: 8,
        trees: 1,
        parallel: false,
    };
    assert!(play.game.delegate(budget).is_ok());
    play.watch();
    assert_eq!(play.recorded().len(), 1);
    assert_eq!(play.told.each_ref().map(Vec::len), [1, 1]);
    assert!(!play.orb_in_play());
    play.view = play.game.undo().unwrap();
    assert_eq!(play.prompt().purpose, Purpose::Throw);
    assert_eq!(play.mat().0.len(), 6);
}

#[test]
fn practice_is_limited_only_while_another_person_waits() {
    assert_eq!(Throwing::at(&[Seat::P0], SIX).practice(), None);
    let mut play = Throwing::at(&[Seat::P0, Seat::P1], SIX);
    assert_eq!(play.practice(), Some(3));
    play.view = play.game.hand_to_agent(Seat::P1).unwrap().unwrap();
    assert_eq!(play.practice(), None);
}
