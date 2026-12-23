//! What "no overlap" says of an icon that the table draws over itself, such as the scroll of a
//! Saga.

use glam::Vec2;
use kit_base::pose::Pose;
use kit_frame::frame::{ElementId, Frame, NameRef, Place, Resolved, Role, StateBits};
use kit_probe::agent::covers::covers;
use kit_probe::agent::{Context, Rule};
use kit_ui::input::{Insets, Size};

/// An element of the table 100 points wide and 140 tall, its left edge at `x`.
fn element(id: u32, role: Role, state: u32, x: f32) -> Resolved {
    Resolved {
        id: ElementId(id),
        parent: u32::MAX,
        role,
        name: NameRef::default(),
        place: Place::named("table"),
        pose: Some(Pose::default()),
        corners: [(0.0, 240.0), (100.0, 240.0), (100.0, 100.0), (0.0, 100.0)]
            .map(|(right, y)| Vec2::new(x + right, y)),
        depth: 0.0,
        opacity: 1.0,
        clip: None,
        interactive: role == Role::Card,
        state: StateBits(state),
        face: None,
        count: 1,
        annotations: Default::default(),
    }
}

/// The rules broken with a card at the left of the window and an icon at `x` in `state`.
fn broken(x: f32, state: u32) -> Vec<Rule> {
    let data = crate::test_data::data();
    let size = Size {
        width: 1600.0,
        height: 900.0,
    };
    let profile = data.profiles.for_size(size);
    let context = Context {
        size_class: profile.size_class,
        checks: profile.checks,
        audit: data.audit,
        size,
        safe_area: Insets::default(),
        at: 0,
    };
    let mut frame = Frame::with_capacity(8, 0, 64);
    frame.resolved = vec![
        element(1, Role::Card, 0, 50.0),
        element(2, Role::Icon, StateBits::PAINTED | state, x),
    ];
    covers(&frame, &context)
        .iter()
        .map(|fault| fault.rule)
        .collect()
}

#[test]
fn an_icon_on_the_table_covers_no_card_once_it_is_at_rest() {
    assert_eq!(broken(100.0, 0), [Rule::Overlap]);
    assert!(broken(160.0, 0).is_empty(), "beside the card");
    assert!(broken(100.0, StateBits::MOVING).is_empty(), "on its way");
}
