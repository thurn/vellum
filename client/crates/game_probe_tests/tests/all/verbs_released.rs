use game_probe::story::{Body, Story};
use glam::Vec2;
use kit_frame::frame::{Frame, Resolved, Role};
use kit_probe::agent::checks::reachable;
use vellum_protocol::script::{Table as Played, time_script};
use vellum_protocol::{GameUpdate, SessionId};

use crate::common::{MS, empty_frame, frame, show, three_beats};
use crate::verbs_point::regular_context;

fn card(frame: &Frame, slot: u32) -> &Resolved {
    frame
        .resolved
        .iter()
        .find(|element| element.role == Role::Card && element.id.0 == slot)
        .expect("the fixture card is drawn")
}

#[test]
fn a_released_card_waiting_to_fly_covers_table_input() {
    let fixture = include_str!("../fixtures/cycling-after-release.txt");
    let Body::Table(story) = Story::parse(fixture).expect("a cycling fixture").body else {
        panic!("expected a table story");
    };
    let [before, after] = story.views.as_slice() else {
        panic!("expected the views before and after cycling");
    };
    let mut show = show();
    let mut scratch = empty_frame();
    let session = SessionId(1);
    show.push(
        Box::new(GameUpdate {
            session,
            view: before.clone(),
        }),
        Vec::new(),
    );
    let drawn = frame(&mut show, &mut scratch, 0);
    let island = card(&drawn, 273);
    assert!(island.interactive);
    let over = island.corners.into_iter().sum::<Vec2>() / 4.0;

    show.carry_card(262, over, MS);
    assert_eq!(show.release_card(None), Some(262));
    let script = after.script.as_ref().expect("cycling has a script");
    show.push(
        Box::new(GameUpdate {
            session,
            view: after.clone(),
        }),
        script.timing.clone(),
    );
    let waiting = frame(&mut show, &mut scratch, 2 * MS);
    let sandbar = card(&waiting, 262);
    let center = sandbar.corners.into_iter().sum::<Vec2>() / 4.0;
    assert!(
        center.distance(over) < 1.0,
        "the discard waits over the Island"
    );
    let faults = reachable(&waiting, &regular_context());
    assert!(faults.is_empty(), "{faults:?}");
    assert!(!card(&waiting, 273).interactive);

    let settled = frame(&mut show, &mut scratch, 2_000 * MS);
    assert!(show.settled());
    assert!(card(&settled, 273).interactive);
}

// Frame checks can catch a jump, but cannot tell whether a script took a card from the
// pointer or whether the recorded flight began at the same pose as the live one.
#[test]
fn only_a_card_that_moves_away_leaves_the_pointer() {
    let (start, cards) = crate::common::before();
    // Playing the Plains also moves the Island along its row. Tap it on its own
    // so the second script turns the card without moving it to another place.
    let (mut tapped, script) = crate::verbs_tap::tapping(&start.view, cards.island, true);
    let timings = time_script(&script, &Played::of(&start.view));
    tapped.script = Some(script);
    let tap = GameUpdate {
        session: start.session,
        view: tapped,
    };
    for (card, (after, timings)) in [
        (cards.land, three_beats(&start, cards)),
        (cards.island, (tap, timings)),
    ] {
        let mut show = show();
        let mut scratch = empty_frame();
        show.push(Box::new(start.clone()), Vec::new());
        frame(&mut show, &mut scratch, 0);
        show.record();
        let slot = usize::from(card.0);
        show.carry_card(slot, Vec2::new(320.0, 250.0), MS);
        let table = show.table();
        let rest = table.rest(slot).expect("the card is on the table");
        let held = show
            .pointer()
            .carried(slot, &rest, (MS, table.camera()), &table.data().pointer)
            .expect("the pointer holds the card");
        show.push(Box::new(after), timings);
        frame(&mut show, &mut scratch, MS);

        if card == cards.island {
            assert_eq!(show.pointer().held(), Some(slot), "the Island only taps");
        } else {
            assert_eq!(show.pointer().held(), None, "the Plains flies out of hand");
            assert_eq!(show.pose(slot, MS), Some(held));
            let script = show.history().last().expect("the play was recorded");
            let track = script.track(slot);
            assert_eq!(track.first().expect("a flight").segment.from, held);
        }
    }
}
