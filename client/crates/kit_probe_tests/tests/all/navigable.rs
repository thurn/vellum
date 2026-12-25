//! The "navigable" check on hand-written stories: the focus keys reach every interactive
//! target, and Confirm's press at a target's press point reaches it.

use kit_probe::agent::navigable::{clipped_focus, navigable};
use kit_probe::agent::{Context, Fault, Rule};
use kit_probe::story::{Player, Story};
use kit_scene::focus_search::initial;
use kit_scene::targets::{Group, Scope, Target, focus_targets, no_table};

fn scene(story: &str) -> (Player, Context) {
    let story: Story = story.parse().expect("a valid story");
    let window = crate::stories::window_for(&story);
    let data = crate::test_data::data();
    let profile = data.profiles.for_size(window.size);
    let context = Context {
        size_class: profile.size_class,
        checks: profile.checks,
        audit: data.audit,
        size: window.size,
        safe_area: window.safe_area,
        at: 0,
    };
    let mut player = Player::new(&story, window, data).expect("the story plays");
    player.stub_atlas();
    (player, context)
}

/// The frame of `story` at its start, its focus targets, and the faults "navigable" finds when
/// `change` has been applied to the targets.
fn faults(story: &str, change: impl FnOnce(&mut Vec<Target>)) -> Vec<Fault> {
    let (mut player, context) = scene(story);
    let frame = player.frame();
    let mut targets = focus_targets(frame, Scope::Screen, &no_table);
    change(&mut targets);
    let first = initial(&targets, Group::Edge, |_| true, None);
    navigable(frame, &targets, first, &context)
}

/// Three buttons in a row and a panel drawn over the right half of the last.
const ROW: &str = concat!(
    "story element 360x240 desktop\n",
    "button \"Back\" #1 12,90 90x48 interactive | fill=#272b32ff\n",
    "button \"Next\" #2 120,90 90x48 interactive | fill=#272b32ff\n",
    "button \"Done\" #3 228,90 90x48 interactive | fill=#272b32ff\n",
    "region \"Panel\" #4 273,60 80x120 | fill=#101010ff\n",
);

#[test]
fn every_target_reached_and_pressed_has_no_fault() {
    assert_eq!(faults(ROW, |_| {}), Vec::new());
}

#[test]
fn a_press_point_under_a_panel_is_a_fault() {
    let faults = faults(ROW, |targets| {
        // Press "Done" at its centre, which the panel covers, rather than on its uncovered part.
        let done = (targets.iter_mut())
            .find(|target| target.id.0 == 3)
            .expect("the half-covered button is a target");
        done.press = glam::Vec2::new(273.0 + 10.0, 114.0);
    });
    assert_eq!(faults.len(), 1, "{faults:#?}");
    assert_eq!(faults[0].rule, Rule::Navigable);
    assert!(
        faults[0].message.contains("reaches region \"Panel\""),
        "{}",
        faults[0].message
    );
}

#[test]
fn a_card_no_key_reaches_is_judged_only_while_nothing_moves() {
    use kit_frame::frame::StateBits;
    let (mut player, context) = scene(concat!(
        "story element 360x240 desktop\n",
        "button \"Back\" #1 12,90 90x48 interactive | fill=#272b32ff\n",
        "card \"Grizzly Bears\" #2 120,90 48x66 interactive\n",
        "button \"Done\" #3 228,90 90x48 interactive | fill=#272b32ff\n",
    ));
    let mut frame = player.frame().clone();
    let mut targets = focus_targets(&frame, Scope::Screen, &no_table);
    // No move reaches a target with no place to measure from.
    let bears = targets.iter_mut().find(|target| target.id.0 == 2).unwrap();
    bears.rect.x = f32::NAN;
    let first = initial(&targets, Group::Edge, |_| true, None);
    let still = navigable(&frame, &targets, first, &context);
    assert_eq!(still.len(), 1, "{still:#?}");
    assert!(still[0].message.starts_with("no focus key reaches card"));
    let other = frame.resolved.iter_mut().find(|e| e.id.0 == 3).unwrap();
    other.state.0 |= StateBits::MOVING;
    assert_eq!(navigable(&frame, &targets, first, &context), Vec::new());
}

#[test]
fn a_control_centred_on_another_is_reached_from_it() {
    // The inner button's centre is the outer one's. Moves between controls with the same
    // centre go in id order, so Right from the outer button reaches the inner one.
    let faults = faults(
        concat!(
            "story element 360x240 desktop\n",
            "button \"Outer\" #1 100,100 120x60 interactive | fill=#272b32ff\n",
            "  button \"Inner\" #2 140,115 40x30 interactive | fill=#444444ff\n",
        ),
        |_| {},
    );
    assert!(faults.is_empty(), "{faults:#?}");
}

#[test]
fn a_row_centred_on_its_list_is_reached_by_list_navigation() {
    let faults = faults(
        concat!(
            "story element 360x240 desktop\n",
            "list \"Choices\" #1 100,100 120x60 interactive\n",
            "  button \"Only choice\" #2 100,100 120x60 interactive | fill=#272b32ff\n",
        ),
        |_| {},
    );
    assert_eq!(faults, Vec::new());
}

#[test]
fn the_entire_highlighted_row_must_fit_even_when_its_center_is_reachable() {
    let (mut player, context) = scene(ROW);
    let mut frame = player.frame().clone();
    let back = frame
        .resolved
        .iter_mut()
        .find(|element| element.id.0 == 1)
        .unwrap();
    let id = back.id;
    let mut clip = kit_scene::hit::bounds(back);
    clip.height -= 12.0;
    back.clip = Some(clip);
    let fault = clipped_focus(&frame, id, &context).unwrap();
    assert_eq!(fault.rule, Rule::Navigable);
    assert!(fault.message.contains("Back"), "{fault:?}");
    assert!(clipped_focus(player.frame(), id, &context).is_none());
}

#[test]
fn differing_initial_focus_and_overlapping_targets_match_with_and_without_overlaps() {
    use kit_probe::agent::navigable::navigable_with_overlaps;
    use kit_scene::focus_search::{Direction, nearest, nearest_each};
    use kit_scene::hit::Overlaps;

    // Two overlapping controls in the same group with slightly offset centres, a coincident pair,
    // and a third control in a separate table group.
    let story = concat!(
        "story element 360x240 desktop\n",
        "button \"Left\" #1 20,90 100x48 interactive | fill=#272b32ff\n",
        "button \"Mid\" #2 70,90 100x48 interactive | fill=#333842ff\n",
        "button \"Coincident\" #3 95,102 50x24 interactive | fill=#3d434fff\n",
        "button \"Right\" #4 220,90 100x48 interactive | fill=#272b32ff\n",
    );
    let (mut player, context) = scene(story);
    let frame = player.frame();
    let mut targets = focus_targets(frame, Scope::Screen, &no_table);
    assert_eq!(targets.len(), 4);
    targets[3].group = Group::Table(1);

    // `nearest_each` agrees with four individual `nearest` calls for every target, including
    // overlapping and coincident controls across groups.
    for target in &targets {
        let each = nearest_each(&targets, target);
        let single = Direction::ALL.map(|dir| nearest(&targets, Some(target), dir));
        assert_eq!(each, single, "mismatch for target {:?}", target.id);
    }

    // `navigable_with_overlaps` agrees with `navigable` across every starting focus index.
    let overlaps = Overlaps::new(frame);
    for first in [None, Some(0), Some(1), Some(2), Some(3)] {
        let without = navigable(frame, &targets, first, &context);
        let with = navigable_with_overlaps(frame, &targets, first, &context, Some(&overlaps));
        assert_eq!(with, without, "mismatch for initial={first:?}");
    }

    // Moving a press point under an overlapping control produces the same fault with and without
    // the shared overlap index.
    targets[0].press = glam::Vec2::new(80.0, 114.0);
    for first in [None, Some(0), Some(3)] {
        let without = navigable(frame, &targets, first, &context);
        let with = navigable_with_overlaps(frame, &targets, first, &context, Some(&overlaps));
        assert_eq!(with, without, "fault mismatch for initial={first:?}");
        assert_eq!(with.len(), 1, "{with:#?}");
        assert_eq!(with[0].rule, Rule::Navigable);
    }
}
