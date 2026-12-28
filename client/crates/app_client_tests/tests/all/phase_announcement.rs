use std::sync::Arc;

use app_client::driver::{Duration, Moment, Page, Recording};
use game_probe::story::{Body, Story};
use kit_base::data::profiles::Touch;
use kit_ui::input::Size;

#[test]
fn the_attacker_prompt_stays_when_the_compact_window_omits_the_step_banner() {
    let stories = app_client::stories::embedded();
    let source = stories
        .iter()
        .find(|source| source.name == "story/game_table/phone-combat-announcement")
        .expect("the combat capture");
    let story = Story::parse(&source.text).unwrap();
    let Body::Capture { capture, .. } = story.body else {
        panic!("the story replays the captured combat");
    };
    let recording = Arc::new(Recording(capture.messages));
    let mut data = crate::test_data::data();
    let profiles = data.profiles.clone().with_touch(Touch::Always);
    Arc::make_mut(&mut data).profiles = profiles;

    let tablet = Size {
        width: 820.0,
        height: 1180.0,
    };
    // Generic layout checks cannot assert that a valid but redundant banner was omitted.
    for (size, show_banner) in [(story.header.window, false), (tablet, true)] {
        let mut page = Page::new(data.clone(), recording.clone(), capture.seat, size).unwrap();
        page.seek(&Moment::At(Duration(capture.at))).unwrap();

        let frame = page.frame();
        let has = |name| {
            frame
                .resolved
                .iter()
                .any(|item| frame.name(item.name) == name)
        };
        assert_eq!(has("step banner"), show_banner);
        assert!(has("Choose attackers."));
        assert!(has("No Attacks"));
        assert!(has("All Attack"));
    }
}
