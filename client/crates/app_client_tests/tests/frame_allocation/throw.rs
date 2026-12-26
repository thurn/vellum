//! The ordinary frame gate boards have no throw in flight. Sample the held card,
//! the tumble and the result using the same allocator as the rest of the HUD.

use super::{ALLOCATIONS, client, deciding};
use app_client::Input;
use glam::Vec2;
use kit_frame::frame::Role;
use kit_ui::input::{Button, Input as DeviceInput, Modifiers, Pointer, PointerKind, PointerPhase};
use std::sync::atomic::Ordering;
use vellum_protocol::prompt::{Purpose, ShapeBody};
use vellum_protocol::protocol::{ObjectId, Status};

pub(super) fn flight_allocates_nothing() {
    const MS: u64 = 1_000_000;
    let mut client = client();
    let Input::Update(mut update) = deciding() else {
        unreachable!()
    };
    let Status::Deciding { decision } = &mut update.view.status else {
        unreachable!()
    };
    decision.source = Some(ObjectId(1));
    *decision.prompt = vellum_protocol::testing::prompt(
        Purpose::Throw,
        "",
        Vec::new(),
        ShapeBody::Throw {
            mat: vec![ObjectId(2)],
            columns: 1,
            sway: 42,
            practice: None,
        },
    );
    client.handle(Input::Update(update));
    client.frame(0);
    let frame = client.frame(500 * MS);
    let card = frame
        .resolved
        .iter()
        .find(|item| item.role == Role::Button && frame.name(item.name) == "Flick to throw")
        .unwrap();
    let home = (card.corners[0] + card.corners[2]) / 2.0;
    let point = |phase, position| {
        Input::Device(DeviceInput::Pointer(Pointer {
            id: 0,
            kind: PointerKind::Mouse,
            phase,
            position,
            button: Button::Primary,
            wheel: Vec2::ZERO,
            modifiers: Modifiers::default(),
        }))
    };
    client.handle(point(PointerPhase::Down, home));
    client.frame(510 * MS);
    for now in [570, 800, 1210, 1300] {
        client.prepare(now * MS);
        let before = ALLOCATIONS.load(Ordering::Relaxed);
        client.frame(now * MS);
        let after = ALLOCATIONS.load(Ordering::Relaxed);
        assert_eq!(after - before, 0, "allocations during a throw at {now} ms");
        if now == 570 {
            client.handle(point(PointerPhase::Up, home - Vec2::Y * 170.0));
            client.frame(580 * MS);
        }
    }
}
