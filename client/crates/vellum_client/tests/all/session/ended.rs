//! A game that has ended is never offered as Continue on the main menu after a quit.

use std::sync::mpsc::channel;

use app_client::{Client, Config, Input};
use kit_ui::input::Input as DeviceInput;
use vellum_client::session::{self, Session};
use vellum_host::Inbox;
use vellum_protocol::StartRequest;

use super::make_unfinished_save;

/// Plays a game against the random agent in `dirs` and concedes it at the human's first
/// decision, waiting for the view of its end, as a player does who concedes from the game.
fn make_conceded_save(dirs: &vellum_shell::Dirs) {
    let (sent, views) = channel();
    let sessions = vellum_shell::sessions(&vellum_cards::CARDS, dirs, move |view| {
        sent.send(view).unwrap();
    });
    sessions
        .start(&StartRequest {
            mode: None,
            match_length: vellum_protocol::MatchLength::One,
            format: None,
            opponents: None,
            agent: "random".to_owned(),
            seed: Some(42),
            fair: false,
            deck: vellum_protocol::RANDOM_DECK.to_owned(),
            opponent_deck: None,
            work: None,
            ante: false,
            supplements: Vec::new(),
        })
        .unwrap();
    let mut conceded = false;
    loop {
        let update = views.recv().expect("the game sends views to its end");
        match update.view.status {
            vellum_session::Status::Deciding { .. } if !conceded => {
                sessions.concede(update.session).unwrap();
                conceded = true;
            }
            vellum_session::Status::Over { .. } => break,
            _ => {}
        }
    }
    sessions.close();
}

/// Launches the app after a quit, and returns whether the main menu offers Continue.
fn launch_after_quit_offers_continue(dirs: &vellum_shell::Dirs) -> bool {
    use kit_frame::frame::Role;
    use kit_ui::input::{Insets, Size};

    std::fs::write(dirs.quit_marker(), b"").unwrap();
    let (sender, inbox) = channel();
    let mut live = session::Live::new(Some(dirs.clone()), Inbox::new(sender, || true));
    let mut client = Client::new(crate::test_data::data(), Config::LARGEST);
    client.handle(Input::Device(DeviceInput::Surface {
        size: Size {
            width: 1728.0,
            height: 1117.0,
        },
        scale: 2.0,
        safe_area: Insets::default(),
    }));
    live.begin();
    loop {
        let input = inbox
            .recv()
            .expect("the live session sends its launch inputs");
        if matches!(input, Input::GameStarted { .. }) {
            panic!("a launch after a quit resumes nothing");
        }
        let agents = matches!(input, Input::Agents(_));
        client.handle(input);
        if agents {
            break;
        }
    }
    client.frame(1_000_000_000);
    let frame = client.frame(2_000_000_000);
    let buttons: Vec<&str> = (frame.resolved.iter())
        .filter(|element| element.role == Role::Button)
        .map(|element| frame.name(element.name))
        .collect();
    assert!(buttons.contains(&"Single Player"), "{buttons:?}");
    live.end();
    buttons.contains(&"Continue")
}

/// A game that ended is never offered on the main menu after a quit: not one the player
/// conceded, and not one whose save a newer build replays differently. Such a replay parts
/// from the record and rebuilds the game from the latest turn's beginning, where it is not
/// over yet, and the menu once offered to continue a game the player had finished. The save
/// says that its game ended, so no replay is needed to tell.
#[test]
fn after_a_game_ends_a_launch_after_a_quit_offers_no_continue() {
    let scratch = tempfile::tempdir().unwrap();
    let data = scratch.path();
    let dirs = vellum_shell::Dirs {
        data: data.to_owned(),
        logs: data.join("logs"),
        bugs: data.join("bugs"),
    };
    make_conceded_save(&dirs);
    assert!(!launch_after_quit_offers_continue(&dirs), "a conceded game");

    // An unfinished game's log in a save that says its game ended stands for a finished game
    // whose replay now stops short of its end.
    std::fs::remove_dir_all(data.join("replays")).unwrap();
    let held = make_unfinished_save(&dirs);
    let mut save: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&held).unwrap()).unwrap();
    save["ended"] = true.into();
    let replay = data.join("replays/1000-1.json");
    std::fs::write(&replay, serde_json::to_vec(&save).unwrap()).unwrap();
    assert!(!launch_after_quit_offers_continue(&dirs), "a finished game");

    // The same save without the field is unfinished, and Continue takes it up.
    save.as_object_mut().unwrap().remove("ended");
    std::fs::write(&replay, serde_json::to_vec(&save).unwrap()).unwrap();
    assert!(
        launch_after_quit_offers_continue(&dirs),
        "an unfinished game"
    );
}
