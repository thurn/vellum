//! The line under a player whose app has lost its link to a game of several people's apps:
//! on the host's app, a press on its Let AI play button asks the session to hand the player's
//! seat to the AI, and the line goes, since the game no longer waits for them. The stories
//! show where the line stands; this checks what the press sends, which no story can.

use app_client::command::SessionCommand;
use app_client::driver::{Page, Recording};
use game_probe::story::{Body, Story};
use kit_base::geometry::Size;
use vellum_protocol::protocol::Side;

#[test]
fn let_ai_play_hands_the_waiting_guests_seat_to_the_ai() {
    let catalog = app_client::stories::embedded();
    let story = catalog
        .iter()
        .find(|source| source.name == "story/game_hud/waiting-for-guest")
        .expect("the waiting guest story");
    let Body::Capture { capture, .. } = Story::parse(&story.text).unwrap().body else {
        panic!("the story is a capture");
    };
    let mut page = Page::new(
        crate::test_data::data(),
        Recording(capture.messages).into(),
        Side::YOU,
        Size {
            width: 1600.0,
            height: 900.0,
        },
    )
    .expect("the recording plays");
    page.still();
    page.find("text \"waiting for Opponent 2\"");
    page.take_commands();
    page.press("button \"Let AI play\"");
    page.still();
    let handed = (page.take_commands().into_iter())
        .filter(|command| matches!(command, SessionCommand::LetAgentPlay(_)))
        .collect::<Vec<_>>();
    assert_eq!(handed, [SessionCommand::LetAgentPlay(2)]);
    assert!(page.try_find("text \"waiting for Opponent 2\"").is_err());
}
