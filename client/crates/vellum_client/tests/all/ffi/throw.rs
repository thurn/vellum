//! Chaos Orb played in an app started as the installed app is (`vellum_client_new`). The app
//! resumes a prepared game, saved as a replay file, and is driven by pointer presses: the person
//! practices a throw and then throws, and the AI throws while the person watches.

use std::path::{Path, PathBuf};

use kit_frame::frame::{Band, Material, Role};
use vellum_cards::names::{CHAOS_ORB, ISLAND, PLAINS};
use vellum_client::ffi::{
    VELLUM_BUTTON_PRIMARY, VELLUM_PHASE_DOWN, VELLUM_PHASE_MOVE, VELLUM_PHASE_UP, last_frame,
    vellum_client_pointer,
};
use vellum_engine::edit::Edit;
use vellum_engine::{Seat, SlotId as _, TurnStep, Zone};
use vellum_protocol::prompt::ShapeBody;
use vellum_protocol::protocol::{Candidate, CandidateIndex, Side, ZoneName};
use vellum_protocol::{PlayerView, Status};
use vellum_session::{Format, Game, ReplayFile, SessionId, StartGame, StopsSetting};
use vellum_test_relay::TestRelay;

use super::app::TestApp;
use super::relay_play::on;
use super::*;

/// The height of a card of the mat in mat units, as `vellum_card::throw` defines it.
const CARD_HEIGHT: f32 = 8800.0;
/// How far a throw at the speed limit carries the card, in mat units.
const FULL_CARRY: f32 = 37_500.0;

/// A game dealt from two decks of one land each and one Chaos Orb, then edited so that
/// `thrower` controls the lands that pay for the Orb and the Orb itself (in hand before
/// casting, or on the battlefield when `activated`), and the other seat two lands. It stops at
/// the thrower's first main phase, or, when `activated`, at the throw itself.
fn prepared(thrower: Seat, activated: bool) -> Game {
    let other = if thrower == Seat::P0 {
        Seat::P1
    } else {
        Seat::P0
    };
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
    };
    let mut game = Game::new(&vellum_cards::CARDS, &start, SessionId(0)).expect("the game deals");
    let mut set_up = false;
    for _ in 0..50 {
        while game.next_view().is_some() {}
        let seat = game.open().unwrap().decider().unwrap();
        let main = game.state().turn().step() == TurnStep::PrecombatMain;
        if !set_up && seat == thrower && main {
            let lands = if activated { 1 } else { 3 };
            let orb_zone = if activated {
                Zone::Battlefield
            } else {
                Zone::Hand
            };
            let mut setup = vec![(other, ISLAND, Zone::Battlefield); 2];
            setup.extend(vec![(thrower, PLAINS, Zone::Battlefield); lands]);
            setup.push((thrower, CHAOS_ORB, orb_zone));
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
            if !activated {
                return game;
            }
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

/// Whether the saved game is waiting at the throw prompt.
fn at_throw(view: &PlayerView) -> bool {
    matches!(
        &view.status,
        Status::Deciding { decision } if matches!(decision.prompt.body, ShapeBody::Throw { .. })
    )
}

#[allow(unsafe_code)]
fn pointer(app: &mut TestApp, phase: u32, x: f32, y: f32) {
    // SAFETY: `app` is live on this thread.
    unsafe {
        vellum_client_pointer(
            app.app,
            VellumPointer {
                kind: VELLUM_POINTER_MOUSE,
                button: VELLUM_BUTTON_PRIMARY,
                phase,
                x,
                y,
                ..VellumPointer::default()
            },
        );
    }
}

/// Flicks the card so fast that it leaves at the speed limit and comes down between the mat's
/// two cards, on both of them.
#[allow(unsafe_code)]
fn flick(app: &mut TestApp) {
    app.wait_for("the card to pick up", |app| {
        app.can_press("Flick to throw") && app.shows("cell 2")
    });
    // SAFETY: `app` is live on this thread.
    let frame = unsafe { last_frame(app.app) }.expect("frame rendered");
    let element = |name: &str, button: bool| {
        (frame.resolved.iter())
            .find(|each| frame.name(each.name) == name && (!button || each.role == Role::Button))
            .unwrap_or_else(|| panic!("no element named {name:?}"))
    };
    let center = |name: &str, button: bool| {
        let element = element(name, button);
        (element.corners[0] + element.corners[2]) * 0.5
    };
    let cell = element("cell 1", false);
    let size = (cell.corners[2] - cell.corners[0]).abs();
    let middle = (center("cell 1", false) + center("cell 2", false)) * 0.5;
    let (x, y) = (middle.x, middle.y + FULL_CARRY * size.y / CARD_HEIGHT);
    let home = center("Flick to throw", true);
    pointer(app, VELLUM_PHASE_DOWN, home.x, home.y);
    app.frame();
    // Wind up far below, then come up to the release point in one stroke.
    pointer(app, VELLUM_PHASE_MOVE, x, y + 3000.0);
    app.frame();
    app.frame();
    pointer(app, VELLUM_PHASE_UP, x, y);
    app.frame();
}

#[test]
#[allow(unsafe_code)]
fn a_person_practices_and_then_throws_in_the_installed_client() {
    let data = tempfile::tempdir().expect("the data folder");
    let path = save(data.path(), &prepared(Seat::P0, false));
    let relay = TestRelay::start();
    let mut app = TestApp::start(on(relay.network()), data.path());
    app.wait_for("the Orb in hand", |app| {
        app.shows(CHAOS_ORB) && app.shows("eligible")
    });
    // The press counts once the opening hand and prompt have finished coming in.
    for _ in 0..30 {
        app.frame();
    }
    // Click the exposed left side of Chaos Orb, clear of the next card in the hand fan.
    // SAFETY: `app` is live on this thread.
    let frame = unsafe { last_frame(app.app) }.expect("frame rendered");
    let orb = frame
        .resolved
        .iter()
        .find(|each| frame.name(each.name) == CHAOS_ORB)
        .expect("Chaos Orb is visible");
    let left = (orb.corners[0] + orb.corners[3]) * 0.5;
    let right = (orb.corners[1] + orb.corners[2]) * 0.5;
    let at = left.lerp(right, 0.15);
    pointer(&mut app, VELLUM_PHASE_DOWN, at.x, at.y);
    app.frame();
    pointer(&mut app, VELLUM_PHASE_UP, at.x, at.y);
    app.frame();
    app.wait_for("the Orb on the battlefield", |_| {
        saved_board(&path).is_some_and(|view| count(&view, CHAOS_ORB, ZoneName::Battlefield) == 1)
    });
    app.wait_for("the Orb on the table", |app| app.shows(CHAOS_ORB));
    app.click(CHAOS_ORB);
    app.wait_for("the choice of a player", |app| {
        app.shows("Choose a player.")
    });
    // A player is picked by a press on their life total.
    // The press counts once the prompt has finished coming in.
    for _ in 0..30 {
        app.frame();
    }
    app.click("Opponent 20");
    app.wait_for("the player picked", |app| app.can_press("Submit 1"));
    app.click("Submit 1");
    app.wait_for("the throw screen", |app| app.can_press("Practice"));
    app.wait_for("the throw saved", |_| {
        saved_board(&path).is_some_and(|view| at_throw(&view))
    });

    let before = std::fs::read(&path).expect("the save reads");
    app.click("Practice");
    flick(&mut app);
    app.wait_for("the practice throw to end", |app| {
        app.can_press("Flick to throw") && app.can_press("Done practicing")
    });
    assert_eq!(
        std::fs::read(&path).expect("the save reads"),
        before,
        "a practice throw changes nothing in the game"
    );
    app.click("Done practicing");

    flick(&mut app);
    app.wait_for("the throw to destroy what it touches", |_| {
        saved_board(&path).is_some_and(|view| destroyed(&view, ISLAND))
    });
    let board = saved_board(&path).expect("the save replays");
    assert_eq!(count(&board, PLAINS, ZoneName::Battlefield), 3);
}

#[test]
#[allow(unsafe_code)]
fn the_ai_throws_and_the_persons_client_shows_it() {
    let data = tempfile::tempdir().expect("the data folder");
    let path = save(data.path(), &prepared(Seat::P1, true));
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
