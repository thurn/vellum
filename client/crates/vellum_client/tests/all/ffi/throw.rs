//! Chaos Orb played in an app started as the installed app is (`vellum_client_new`). The app
//! resumes a prepared game, saved as a replay file, in which the AI throws while the person
//! watches.

use std::path::{Path, PathBuf};

use kit_frame::frame::{Band, Material};
use vellum_cards::names::{CHAOS_ORB, ISLAND, PLAINS};
use vellum_client::ffi::last_frame;
use vellum_engine::edit::Edit;
use vellum_engine::{Seat, SlotId as _, TurnStep, Zone};
use vellum_protocol::prompt::ShapeBody;
use vellum_protocol::protocol::{Candidate, CandidateIndex, Side, ZoneName};
use vellum_protocol::{PlayerView, Status};
use vellum_session::{Format, Game, ReplayFile, SessionId, StartGame, StopsSetting};
use vellum_test_relay::TestRelay;

use super::app::TestApp;
use super::relay_play::on;

/// A game dealt from two decks of one land each and one Chaos Orb, then edited so that the
/// second seat controls the Orb and a land that pays for it, and the first seat two lands. It
/// stops at the throw itself.
fn prepared() -> Game {
    let (thrower, other) = (Seat::P1, Seat::P0);
    let mut decks = vec![vec![(60, ISLAND.into())]; 2];
    decks[thrower.index()] = vec![(59, PLAINS.into()), (1, CHAOS_ORB.into())];
    let start = StartGame {
        seed: 7,
        format: Format::CONSTRUCTED,
        decks,
        humans: vec![Seat::P0, Seat::P1],
        agents: Vec::new(),
        stops: StopsSetting::SMART,
        sideboards: Vec::new(),
        ante: false,
        supplements: Vec::new(),
    };
    let mut game = Game::new(&vellum_cards::CARDS, &start, SessionId(0)).expect("the game deals");
    let mut set_up = false;
    for _ in 0..50 {
        while game.next_view().is_some() {}
        let seat = game.open().unwrap().decider().unwrap();
        let main = game.state().turn().step() == TurnStep::PrecombatMain;
        if !set_up && seat == thrower && main {
            let mut setup = vec![(other, ISLAND, Zone::Battlefield); 2];
            setup.push((thrower, PLAINS, Zone::Battlefield));
            setup.push((thrower, CHAOS_ORB, Zone::Battlefield));
            for (owner, name, zone) in setup {
                let state = game.state();
                let slot = state
                    .library(owner)
                    .iter()
                    .copied()
                    .find(|&slot| state.definition_name(game.table(), slot) == name)
                    .expect("the card is in its owner's library");
                let edit = Edit::Move {
                    object: slot.to().unwrap(),
                    zone,
                    position: None,
                };
                game.edit(edit, false).unwrap();
            }
            set_up = true;
        }
        let view = game.view_for(seat);
        let Status::Deciding { decision } = &view.status else {
            panic!("seat {seat:?} has no decision: {:?}", view.status);
        };
        if matches!(decision.prompt.body, ShapeBody::Throw { .. }) {
            return game;
        }
        let wanted = decision.candidates.iter().position(|candidate| {
            matches!(
                candidate.option,
                Candidate::Activate { .. }
                    | Candidate::Player {
                        player: Side::OPPONENT
                    }
            )
        });
        let index = wanted.filter(|_| set_up && seat == thrower).unwrap_or(0);
        let index = CandidateIndex(u16::try_from(index).unwrap());
        game.choose(game.answer(decision.id, index).unwrap());
    }
    panic!("the game never reached the position");
}

/// Saves `game` in `data` as the newest saved game, which an app started on `data` resumes,
/// with the person in the first seat and the AI in the second.
fn save(data: &Path, game: &Game) -> PathBuf {
    let mut replay: ReplayFile = game.replay().clone();
    replay.humans = vec![Seat::P0.get()];
    replay.agents = vec![(Seat::P1.get(), "greedy".to_owned())];
    let dirs = vellum_shell::Dirs::new(data, data.join("logs"), vellum_shell::Profile::current());
    let replays = dirs.data.join("replays");
    std::fs::create_dir_all(&replays).expect("the replay folder is made");
    let path = replays.join("1.000000000-7.json");
    replay.save(&path).expect("the game saves");
    path
}

/// The board of the game saved at `path`, or `None` while the app is writing it.
fn saved_board(path: &Path) -> Option<PlayerView> {
    let file = ReplayFile::load(path, &vellum_cards::CARDS).ok()?;
    let (_, view) = Game::from_replay(&vellum_cards::CARDS, &file, SessionId(0)).ok()?;
    Some(view)
}

/// How many cards named `name` the saved game has in `zone`.
fn count(view: &PlayerView, name: &str, zone: ZoneName) -> usize {
    (view.objects.iter())
        .filter(|object| object.zone == zone && object.name.as_deref() == Some(name))
        .count()
}

/// Whether the saved game shows the Orb and both lands it was thrown at in the graveyards.
fn destroyed(view: &PlayerView, land: &str) -> bool {
    count(view, CHAOS_ORB, ZoneName::Graveyard) == 1 && count(view, land, ZoneName::Graveyard) == 2
}

#[test]
#[allow(unsafe_code)]
fn the_ai_throws_and_the_persons_client_shows_it() {
    let data = tempfile::tempdir().expect("the data folder");
    let path = save(data.path(), &prepared());
    let relay = TestRelay::start();
    let mut app = TestApp::start(on(relay.network()), data.path());
    // The watched throw draws the mat's two cards and the thrown one in the layer above the
    // table. The person is given nothing to throw with.
    app.wait_for("the AI's throw", |app| {
        // SAFETY: `app` is live on this thread.
        let frame = unsafe { last_frame(app.app) }.expect("frame rendered");
        let layer = Band::Layer as usize;
        let cards = frame.draws[frame.bands[layer] as usize..frame.bands[layer + 1] as usize]
            .iter()
            .filter(|draw| draw.material == Material::Card as u8)
            .count();
        cards >= 3 && !app.shows("Flick to throw")
    });
    app.wait_for("the table after the throw", |app| {
        app.at_table() && saved_board(&path).is_some_and(|view| destroyed(&view, ISLAND))
    });
}
