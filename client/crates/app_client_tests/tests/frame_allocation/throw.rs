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
use vellum_protocol::script::{Act, Table, time_script};
use vellum_protocol::testing::{ScriptBuilder, ViewBuilder};
use vellum_protocol::throw::Release;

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

/// Another player's throw, sampled as the mat fades in, as the card flies and as it lies among
/// the cards it touched.
pub(super) fn a_watched_flight_allocates_nothing() {
    const MS: u64 = 1_000_000;
    let mut client = client();
    let mut before = ViewBuilder::sample();
    before.script(ScriptBuilder::reset().build());
    let before = before.update();
    let mut script = ScriptBuilder::default();
    script.beat([Act::Throw {
        object: before.view.objects[10].clone(),
        mat: before.view.battlefield.clone(),
        release: Release {
            vy: -750,
            ..Release::default()
        },
    }]);
    let mut script = script.build();
    script.timing = time_script(&script, &Table::of(&before.view));
    let mut after = before.clone();
    after.view.script = Some(script);
    client.handle(Input::Update(Box::new(before)));
    client.frame(0);
    client.handle(Input::Update(Box::new(after)));
    client.frame(MS);
    client.frame(2 * MS);
    for now in [100, 300, 700, 900, 1300, 1950] {
        client.prepare(now * MS);
        let before = ALLOCATIONS.load(Ordering::Relaxed);
        client.frame(now * MS);
        let after = ALLOCATIONS.load(Ordering::Relaxed);
        assert_eq!(
            after - before,
            0,
            "allocations as a throw is watched at {now} ms"
        );
    }
}
