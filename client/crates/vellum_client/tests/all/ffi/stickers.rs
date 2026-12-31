//! An app started as the installed app is (`vellum_client_new`) resumes a game at the question which
//! sticker goes on an object: it shows both players' sheets, and its Back button asks for the object
//! again in the live game.

use vellum_cards::CARDS;
use vellum_cards::names::{ISLAND, MOUNTAIN, TICKETOMATON};
use vellum_engine::Seat;
use vellum_engine::card::Purpose;
use vellum_protocol::{CandidateIndex, Status};
use vellum_session::prompt::ButtonId;
use vellum_session::protocol::Candidate;
use vellum_session::{Format, Game, SessionId, StartGame, StopsSetting};
use vellum_test_relay::TestRelay;

use super::app::TestApp;
use super::relay_play::on;
use super::supplements::{listed, opened, write};

/// Plays lands and robots until a robot asks which sticker goes on the permanent chosen of two.
fn to_the_sticker(game: &mut Game) {
    loop {
        let mut last = None;
        while let Some(view) = game.next_view() {
            last = Some(view);
        }
        let view = last.expect("the game goes on");
        let Status::Deciding { decision } = &view.status else {
            panic!("the game ended with no second robot: {:?}", view.status);
        };
        let prompt = &decision.prompt;
        if prompt.purpose == Purpose::ChooseSticker
            && prompt
                .buttons
                .iter()
                .any(|button| button.id == ButtonId::Back)
        {
            return;
        }
        let wanted: [fn(&Candidate) -> bool; 3] = [
            |c| matches!(c, Candidate::Keep | Candidate::PlayLand { .. }),
            |c| matches!(c, Candidate::Cast { .. }),
            |c| matches!(c, Candidate::Object { .. }),
        ];
        let index = (wanted.iter())
            .find_map(|wanted| (decision.candidates.iter()).position(|c| wanted(&c.option)))
            .unwrap_or(0);
        let index = CandidateIndex(u16::try_from(index).expect("few candidates"));
        let answer = game
            .answer(decision.id, index)
            .expect("a candidate of the decision");
        game.choose(answer);
    }
}

#[test]
fn a_resumed_game_shows_the_sheets_and_back_asks_for_the_object_again() {
    let data = tempfile::tempdir().expect("the data folder");
    let sheets = |numbers: &[(u8, &str)]| opened(listed(&[], numbers));
    let start = StartGame {
        seed: 7,
        format: Format::CONSTRUCTED,
        decks: vec![
            vec![(30, TICKETOMATON.to_owned()), (30, MOUNTAIN.to_owned())],
            vec![(60, ISLAND.to_owned())],
        ],
        humans: vec![Seat::P0],
        agents: vec![(Seat::P1, "greedy".to_owned())],
        stops: StopsSetting::SMART,
        sideboards: Vec::new(),
        ante: false,
        supplements: vec![
            sheets(&[(1, "sunf:1"), (1, "sunf:2"), (1, "sunf:3")]),
            sheets(&[(1, "sunf:4")]),
        ],
    };
    let mut game = Game::new(&CARDS, &start, SessionId(0)).expect("the game deals");
    to_the_sticker(&mut game);
    write(data.path(), game.replay());

    let relay = TestRelay::start();
    let mut app = TestApp::start(on(relay.network()), data.path());
    app.wait_for(
        "the choice of a sticker beside both players' sheets",
        |app| {
            [
                "Choose a sticker.",
                "“Brushwagg”",
                "Your Sticker Sheets",
                "Opponent's Sticker Sheets",
            ]
            .iter()
            .all(|name| app.shows(name))
        },
    );
    app.click("Back");
    app.wait_for("the choice of the object", |app| {
        app.shows("Choose an object to sticker.")
    });
}
