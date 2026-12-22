//! The silence timer follows the decision maker, even when the active player stays the same.

use super::{SessionId, Status, Tier, dummy_tick, sentry_warnings, view_update, warning_hooks};
use std::time::Duration;
use vellum_client::app::telemetry::AI_SILENT_AFTER;

#[test]
fn human_waits_cancel_the_ai_timer_and_a_later_search_can_time_out_again() {
    let _guard = super::super::write_failures::hook_lock();
    let (mut hooks, clock, _data) = warning_hooks("human-wait", true, false);
    let session = SessionId(1);
    // The host waited through one precombat choice and two attack choices.
    for seconds in [144, 73, 69] {
        hooks.input(&view_update(session, Status::Thinking));
        clock.advance(AI_SILENT_AFTER / 2);
        hooks.input(&view_update(session, Status::WaitingForHuman));
        clock.advance(Duration::from_secs(seconds));
        hooks.frame(Tier::Enhanced, &dummy_tick());
        assert!(hooks.take_ai_silent_hint().is_none());
    }
    assert!(sentry_warnings(&hooks).is_empty());

    for count in 1..=2 {
        hooks.input(&view_update(session, Status::Thinking));
        clock.advance(AI_SILENT_AFTER);
        hooks.frame(Tier::Enhanced, &dummy_tick());
        assert!(hooks.take_ai_silent_hint().is_some());
        hooks.frame(Tier::Enhanced, &dummy_tick());
        assert!(hooks.take_ai_silent_hint().is_none());
        hooks.input(&view_update(session, Status::WaitingForHuman));
        clock.advance(AI_SILENT_AFTER);
        hooks.frame(Tier::Enhanced, &dummy_tick());
        assert!(hooks.take_ai_silent_hint().is_none());
        assert_eq!(sentry_warnings(&hooks).len(), count);
    }
}

/// Play the views that surrounded the long guest decisions. A fixture does not record how
/// long the guest took, so hold each remote decision beyond the silence threshold.
#[test]
fn captured_human_waits_raise_neither_a_warning_nor_a_notice() {
    use app_client::Input;
    use app_client::driver::Recording;
    use game_probe::story::{Body, Story};

    let _guard = super::super::write_failures::hook_lock();
    let (mut hooks, clock, _data) = warning_hooks("remote-decisions", true, false);
    for source in [
        include_str!("../../../../game_table/stories/human-wait-end.story"),
        include_str!("../../../../game_table/stories/human-wait-attack.story"),
        include_str!("../../../../game_table/stories/human-wait-block.story"),
    ] {
        let Body::Capture { capture, .. } = Story::parse(source).unwrap().body else {
            panic!("expected a capture");
        };
        let mut waited = false;
        for update in Recording(capture.messages).views().unwrap() {
            let remote = update.view.status == Status::WaitingForHuman;
            hooks.input(&Input::Update(Box::new(update)));
            if remote {
                waited = true;
                clock.advance(AI_SILENT_AFTER + Duration::from_secs(1));
            }
            hooks.frame(Tier::Enhanced, &dummy_tick());
            assert!(hooks.take_ai_silent_hint().is_none());
        }
        assert!(waited);
        assert!(sentry_warnings(&hooks).is_empty());
    }
}
