//! A save, a rewind and an undo in the middle of the casts that an effect lets a player make from
//! outside the game, one after another as it resolves (Spawnsire of Ulamog). The cards are objects
//! only while the ability resolves, so each replay has to make them again.
//! In a match, wishes and companions use the decks submitted for each game.

use crate::common::english;
use vellum_cards::{CARDS, names};
use vellum_engine::edit::Edit;
use vellum_engine::ids::SlotId as _;
use vellum_engine::state::{TurnStep, Zone, ZoneKey};
use vellum_engine::{LargeSlot, Seat};
use vellum_session::{
    CandidateIndex, Format, Game, SessionId, StartGame, Status, StopsSetting, migrate,
};

const SESSION: SessionId = SessionId(1);
const CRUSHER: &str = names::ULAMOGS_CRUSHER;

/// The human's first main phase, with Spawnsire of Ulamog and the mana for its last ability on the
/// battlefield, and two Crushers and a card of no Eldrazi in the sideboard.
fn game() -> Game {
    let deck = vec![
        (40, names::ISLAND.to_owned()),
        (4, names::SPAWNSIRE_OF_ULAMOG.to_owned()),
    ];
    let outside = vec![
        (2, CRUSHER.to_owned()),
        (1, names::GRIZZLY_BEARS.to_owned()),
    ];
    let start = StartGame {
        seed: 1,
        format: Format::CONSTRUCTED,
        decks: vec![deck.clone(), deck],
        humans: vec![Seat::P0],
        agents: StartGame::others(2, &[Seat::P0], "random"),
        stops: StopsSetting::EXACT,
        sideboards: vec![outside, Vec::new()],
        ante: false,
        supplements: Vec::new(),
    };
    let mut game = Game::new(&CARDS, &start, SESSION).unwrap();
    play_on(&mut game);
    while game.state().turn().active() != Seat::P0
        || game.state().turn().step() != TurnStep::PrecombatMain
    {
        choose(&mut game, 0);
    }
    for (name, count) in [(names::SPAWNSIRE_OF_ULAMOG, 1), (names::ISLAND, 20)] {
        let state = game.state();
        let cards = state.zone(ZoneKey::Of(Seat::P0, Zone::Library))
            | state.zone(ZoneKey::Of(Seat::P0, Zone::Hand));
        let cards: Vec<LargeSlot> = cards
            .sorted(|slot| (slot.index(), slot))
            .into_iter()
            .filter(|&(_, slot)| state.definition_name(game.table(), slot) == name)
            .map(|(_, slot)| slot.to().unwrap())
            .take(count)
            .collect();
        assert_eq!(cards.len(), count, "{name}");
        for object in cards {
            let edit = Edit::Move {
                object,
                zone: Zone::Battlefield,
                position: None,
            };
            game.edit(edit, false).unwrap();
        }
    }
    play_on(&mut game);
    game
}

fn play_on(game: &mut Game) {
    while game.next_view().is_some() {}
}

fn choose(game: &mut Game, index: usize) {
    let open = game.open().expect("an open decision");
    let index = CandidateIndex(u16::try_from(index).unwrap());
    let answer = open.answer(open.id(), index).unwrap();
    game.choose(answer);
    play_on(game);
}

fn labels(game: &mut Game) -> Vec<String> {
    let view = game.view();
    let Status::Deciding { decision } = &view.status else {
        panic!("{:?}", view.status);
    };
    (decision.candidates.iter())
        .map(|c| english(&c.label))
        .collect()
}

/// Whether the open decision offers a Crusher from outside the game.
fn offers_a_crusher(game: &mut Game) -> Option<usize> {
    let cast = format!("Cast {CRUSHER}");
    labels(game).iter().position(|l| l.contains(&cast))
}

fn crushers_on_the_stack(game: &Game) -> usize {
    let state = game.state();
    (state
        .zone(ZoneKey::Stack)
        .sorted(|slot| (slot.index(), slot))
        .into_iter())
    .filter(|&(_, slot)| state.definition_name(game.table(), slot) == CRUSHER)
    .count()
}

/// [`game`] with the ability resolving and one Crusher cast, as the second is offered.
fn between_the_casts() -> Game {
    let mut game = game();
    let options = labels(&mut game);
    let ability = (options.iter())
        .position(|l| l.contains("{20}"))
        .unwrap_or_else(|| panic!("the ability is not offered in {options:?}"));
    choose(&mut game, ability);
    for _ in 0..40 {
        if let Some(cast) = offers_a_crusher(&mut game) {
            choose(&mut game, cast);
            assert!(offers_a_crusher(&mut game).is_some(), "the second");
            return game;
        }
        choose(&mut game, 0);
    }
    panic!("nothing was offered: {:?}", labels(&mut game));
}

/// The save is read back from its bytes, as a game resumed after the app closed is.
#[test]
fn a_save_between_the_casts_replays_and_plays_on() {
    let game = between_the_casts();
    let bytes = game.replay().to_bytes().unwrap();
    let saved = migrate::to_current(serde_json::from_slice(&bytes).unwrap(), &CARDS).unwrap();
    let (mut again, _) = Game::replay_exactly(&CARDS, &saved, SESSION).unwrap();
    assert_eq!(again.state_hash(), game.state_hash());
    let second = offers_a_crusher(&mut again).expect("the second is offered still");
    choose(&mut again, second);
    assert_eq!(crushers_on_the_stack(&again), 2);
    let left = again.state().offered_sideboard(Seat::P0);
    assert!(left.is_empty(), "the Bears are offered to nobody");
}

#[test]
fn an_undo_between_the_casts_offers_the_first_again() {
    let mut game = between_the_casts();
    game.undo().unwrap();
    play_on(&mut game);
    let first = offers_a_crusher(&mut game).expect("the first is offered again");
    choose(&mut game, first);
    let second = offers_a_crusher(&mut game).expect("the second is offered still");
    choose(&mut game, second);
    assert_eq!(crushers_on_the_stack(&game), 2);
    assert_eq!(offers_a_crusher(&mut game), None, "there are two");
}

pub(crate) mod matches {
    use std::sync::mpsc::{Receiver, channel};

    use vellum_engine::card::Purpose;
    use vellum_protocol::match_play::MatchView;
    use vellum_session::ipc::{ChooseRequest, SubmitSideboardRequest};
    use vellum_session::protocol::{Candidate, DecisionView, Side, ZoneName};
    use vellum_session::{GameUpdate, PlayerView, ReplayFile, Sessions};

    use super::*;

    pub(crate) fn duel(seed: u64, main: &[(u8, &str)], outside: &[(u8, &str)]) -> StartGame {
        let owned =
            |list: &[(u8, &str)]| list.iter().map(|&(n, name)| (n, name.to_owned())).collect();
        StartGame {
            seed,
            format: Format::CONSTRUCTED,
            decks: vec![owned(main), owned(&[(60, names::FOREST)])],
            humans: vec![Seat::P0, Seat::P1],
            agents: Vec::new(),
            stops: StopsSetting::SMART,
            sideboards: vec![owned(outside), Vec::new()],
            ante: false,
            supplements: Vec::new(),
        }
    }

    pub(crate) struct MatchGame {
        sessions: Sessions,
        guest: Receiver<GameUpdate>,
        views: [GameUpdate; 2],
    }

    impl MatchGame {
        pub(crate) fn new(opening: &StartGame) -> Self {
            let (send, guest) = channel();
            let sessions = Sessions::new(&CARDS, None, |_| {}).on_calling_thread();
            sessions.set_seat_views(Box::new(move |seat, update| {
                assert_eq!(seat, Seat::P1);
                send.send(update).unwrap();
            }));
            sessions.start_match(opening).unwrap();
            let views = [
                sessions.current().unwrap(),
                guest.try_iter().last().unwrap(),
            ];
            Self {
                sessions,
                guest,
                views,
            }
        }

        fn play_on(&mut self) {
            self.views = [
                self.sessions.current().unwrap(),
                self.guest.try_iter().last().unwrap(),
            ];
        }

        pub(crate) fn view(&self, seat: Seat) -> &PlayerView {
            &self.views[seat.index()].view
        }

        pub(crate) fn match_view(&self, seat: Seat) -> &MatchView {
            self.view(seat).match_view.as_ref().unwrap()
        }

        pub(crate) fn choose(&mut self, seat: Seat, index: usize) {
            let decision = decision(self.view(seat)).id;
            self.sessions
                .choose_as(
                    seat,
                    ChooseRequest {
                        decision,
                        index: CandidateIndex(u16::try_from(index).unwrap()),
                        continuation: None,
                    },
                )
                .unwrap();
            self.play_on();
        }

        /// Keep opening hands, play a land when offered, and otherwise take the first choice.
        pub(crate) fn play_until(&mut self, want: impl Fn(&PlayerView, &DecisionView) -> bool) {
            for _ in 0..200 {
                let seat = [Seat::P0, Seat::P1]
                    .into_iter()
                    .find(|&seat| matches!(self.view(seat).status, Status::Deciding { .. }))
                    .expect("the game has a decision");
                let view = self.view(seat);
                let open = decision(view);
                if seat == Seat::P0 && want(view, open) {
                    return;
                }
                let index = open
                    .candidates
                    .iter()
                    .position(|c| matches!(c.option, Candidate::Keep | Candidate::PlayLand { .. }));
                self.choose(seat, index.unwrap_or(0));
            }
            panic!(
                "the expected decision was not reached: {:?}",
                self.view(Seat::P0).status
            );
        }

        pub(crate) fn concede(&mut self, seat: Seat) {
            self.sessions
                .concede_as(seat, self.views[seat.index()].session)
                .unwrap();
            self.play_on();
        }

        pub(crate) fn next_game(&mut self, edit: impl FnOnce(&mut [SubmitSideboardRequest; 2])) {
            let mut submissions = [Seat::P0, Seat::P1].map(|seat| {
                let view = self.match_view(seat);
                SubmitSideboardRequest {
                    match_id: view.match_id,
                    completed_game: view.game_number,
                    main: view.sideboard.as_ref().unwrap().opening.main.clone(),
                    basic_additions: Vec::new(),
                }
            });
            edit(&mut submissions);
            for (seat, request) in [Seat::P0, Seat::P1].into_iter().zip(submissions) {
                self.sessions.submit_sideboard_as(seat, &request).unwrap();
            }
            self.play_on();
        }

        pub(crate) fn restart(&mut self, opening: &StartGame) -> ReplayFile {
            self.sessions.start_match(opening).unwrap();
            self.play_on();
            self.sessions.current_replay().unwrap()
        }
    }

    pub(crate) fn decision(view: &PlayerView) -> &DecisionView {
        let Status::Deciding { decision } = &view.status else {
            panic!("expected a decision, got {:?}", view.status);
        };
        decision
    }

    const WISH: &str = names::BURNING_WISH;
    const ASSAULT: &str = "Relentless Assault";
    const SPIKE: &str = "Lava Spike";

    fn wish(game: &mut MatchGame, expected: &[&str], target: &str) {
        let cast = |view: &PlayerView, open: &DecisionView| {
            open.candidates.iter().position(|c| {
                matches!(c.option, Candidate::Cast { slot, .. } if view.objects.iter().any(|o|
                    o.slot == slot && o.name.as_deref() == Some(WISH)))
            })
        };
        game.play_until(|view, open| cast(view, open).is_some());
        let view = game.view(Seat::P0);
        game.choose(Seat::P0, cast(view, decision(view)).unwrap());
        game.play_until(|_, open| open.prompt.purpose == Purpose::Wish);
        let open = decision(game.view(Seat::P0));
        let mut names: Vec<_> = open
            .candidates
            .iter()
            .filter(|c| matches!(c.option, Candidate::Number { .. }))
            .map(|c| english(&c.label))
            .collect();
        names.sort();
        assert_eq!(names, expected);
        let pick = open
            .candidates
            .iter()
            .position(|c| english(&c.label) == target)
            .unwrap();
        game.choose(Seat::P0, pick);
        assert!(
            game.view(Seat::P0)
                .objects
                .iter()
                .any(|o| o.owner == Side::YOU
                    && o.zone == ZoneName::Hand
                    && o.name.as_deref() == Some(target))
        );
    }

    #[test]
    fn best_of_three_outside_wishes_use_the_submitted_sideboard() {
        let opening = duel(
            7,
            &[(56, names::MOUNTAIN), (4, WISH)],
            &[(1, ASSAULT), (1, SPIKE)],
        );
        let mut game = MatchGame::new(&opening);
        wish(&mut game, &[SPIKE, ASSAULT], ASSAULT);

        game.concede(Seat::P0);
        let split = &game
            .match_view(Seat::P0)
            .sideboard
            .as_ref()
            .unwrap()
            .opening;
        assert_eq!(
            split.sideboard, opening.sideboards[0],
            "the wish only moved a card for game one"
        );
        game.next_game(|[mine, _]| mine.main.push((1, ASSAULT.to_owned())));
        wish(&mut game, &[SPIKE], SPIKE);

        game.concede(Seat::P1);
        game.next_game(|[mine, _]| mine.main.retain(|(_, name)| name != ASSAULT));
        wish(&mut game, &[SPIKE, ASSAULT], ASSAULT);
    }

    fn companion_or_keep(game: &mut MatchGame) -> &DecisionView {
        game.play_until(|_, open| {
            open.prompt.purpose == Purpose::Companion
                || open.candidates.iter().any(|c| c.option == Candidate::Keep)
        });
        decision(game.view(Seat::P0))
    }

    #[test]
    fn best_of_three_outside_companion_checks_the_submitted_main() {
        let lurrus = names::LURRUS_OF_THE_DREAM_DEN;
        let mage = names::TRINKET_MAGE;
        let opening = duel(7, &[(60, names::ISLAND)], &[(1, lurrus), (1, mage)]);
        let mut game = MatchGame::new(&opening);
        let reveal = companion_or_keep(&mut game);
        assert_eq!(reveal.prompt.purpose, Purpose::Companion);
        let pick = reveal
            .candidates
            .iter()
            .position(|c| english(&c.label) == lurrus)
            .unwrap();
        game.choose(Seat::P0, pick);

        game.concede(Seat::P0);
        game.next_game(|[mine, _]| mine.main.push((1, mage.to_owned())));
        assert_ne!(
            companion_or_keep(&mut game).prompt.purpose,
            Purpose::Companion
        );

        game.concede(Seat::P1);
        game.next_game(|[mine, _]| mine.main.retain(|(_, name)| name != mage));
        let reveal = companion_or_keep(&mut game);
        assert_eq!(reveal.prompt.purpose, Purpose::Companion);
        assert!(
            reveal
                .candidates
                .iter()
                .any(|c| english(&c.label) == lurrus)
        );
    }
}
