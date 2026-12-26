//! Layout checks see the mat and the pickup target. Only a driven game can compare
//! the outgoing release with the projected position of the card at rest.

use app_client::Client;
use app_client::command::SessionCommand;
use glam::{Vec2, Vec3};
use kit_frame::frame::{Material, Role};
use kit_ui::input::PointerPhase::{Cancel, Down, Move, Up};
use vellum_protocol::prompt::{Click, Purpose, ShapeBody};
use vellum_protocol::protocol::ObjectId;
use vellum_protocol::testing;
use vellum_protocol::throw::{HEIGHT, WIDTH, land};

use super::flat_layer::{centre, client, deciding, edges, find, pointer};
use super::touch::finger;

const MS: u64 = 1_000_000;

fn mat() -> (Client, Vec2) {
    let mut client = client();
    let mut prompt = testing::prompt(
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
    prompt.about.push(ObjectId(1));
    client.handle(deciding(prompt));
    client.frame(0);
    let frame = client.frame(500 * MS);
    let home = centre(frame, find(frame, Role::Button, "Flick to throw"));
    (client, home)
}

fn clicks(client: &mut Client) -> Vec<Click> {
    std::iter::from_fn(|| client.next_command())
        .filter_map(|command| match command {
            SessionCommand::Click(request) => Some(request.click),
            _ => None,
        })
        .collect()
}

#[test]
#[allow(
    clippy::cast_precision_loss,
    reason = "card dimensions and positions fit in single precision"
)]
fn flick_lands_on_the_session_result_before_the_click() {
    let (mut client, home) = mat();
    let frame = client.frame(500 * MS);
    let cell = find(frame, Role::Region, "cell 1");
    let origin = centre(frame, cell);
    let (x, y, right, bottom) = edges(frame, cell);
    let scale = Vec2::new((right - x) / WIDTH as f32, (bottom - y) / HEIGHT as f32);

    client.handle(pointer(Down, home));
    client.frame(580 * MS);
    client.handle(pointer(Move, home));
    client.frame(650 * MS);
    client.handle(pointer(Up, home - Vec2::Y * 170.0));
    client.frame(975 * MS);
    assert!(clicks(&mut client).is_empty());
    let frame = client.frame(1300 * MS);
    let centers: Vec<_> = frame
        .draws
        .iter()
        .filter(|draw| draw.material == Material::Card as u8)
        .map(|draw| {
            let m = draw.model;
            let ndc = frame
                .view_projection
                .project_point3(Vec3::new(m[3], m[7], m[11]));
            Vec2::new((ndc.x + 1.0) * 720.0, (1.0 - ndc.y) * 450.0)
        })
        .collect();
    client.frame(2100 * MS);
    client.frame(2500 * MS);
    let sent = clicks(&mut client);
    let [Click::Throw { release }] = sent.as_slice() else {
        panic!("{sent:?}")
    };
    let rest = land(*release);
    assert!(rest.turned_over());
    let expected = origin + scale * Vec2::new(rest.x as f32, rest.y as f32);
    assert!(
        centers.iter().any(|center| center.distance(expected) < 1.0),
        "{centers:?} should include {expected}"
    );
}

#[test]
fn a_pause_before_release_loses_the_speed_of_the_drag() {
    let (mut client, home) = mat();
    client.handle(pointer(Down, home));
    client.frame(560 * MS);
    let end = home - Vec2::Y * 210.0;
    client.handle(pointer(Move, end));
    client.frame(800 * MS);
    client.handle(pointer(Up, end));
    let frame = client.frame(1500 * MS);
    find(frame, Role::Text, "Didn't turn over");
    client.frame(2400 * MS);
    let sent = clicks(&mut client);
    let [Click::Throw { release }] = sent.as_slice() else {
        panic!("{sent:?}")
    };
    assert_eq!((release.vx, release.vy), (0, 0));
}

#[test]
fn cancelling_a_touch_returns_the_card_without_throwing() {
    let (mut client, home) = mat();
    client.handle(finger(1, Down, home));
    client.frame(550 * MS);
    let end = home - Vec2::Y * 210.0;
    client.handle(finger(1, Move, end));
    let held = client.frame(600 * MS);
    assert!(
        !held
            .resolved
            .iter()
            .any(|item| item.role == Role::Button && held.name(item.name) == "Flick to throw")
    );
    client.handle(finger(1, Cancel, end));
    let frame = client.frame(2400 * MS);
    assert_eq!(
        centre(frame, find(frame, Role::Button, "Flick to throw")),
        home
    );
    assert!(clicks(&mut client).is_empty());
}
