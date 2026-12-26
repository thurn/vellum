//! Layout checks see the mat and the pickup target. Only a driven game can compare
//! the outgoing release with the projected position of the card at rest.

use app_client::command::SessionCommand;
use app_client::{Client, Input};
use glam::{Vec2, Vec3};
use kit_base::tokens::color;
use kit_frame::frame::{Material, Role};
use kit_ui::input::Input as DeviceInput;
use kit_ui::input::PointerPhase::{Cancel, Down, Move, Up};
use kit_ui::input::{
    Key, KeyCode, KeyPhase, Lifecycle, Modifiers, Nav, NavPhase, PadButton, PadDirection, PadEvent,
    PadMove, PadStick,
};
use vellum_protocol::GameUpdate;
use vellum_protocol::prompt::{Click, Purpose, ShapeBody};
use vellum_protocol::protocol::{ObjectId, Why, ZoneName};
use vellum_protocol::script::{Act, Subject};
use vellum_protocol::testing;
use vellum_protocol::throw::{HEIGHT, Release, WIDTH, land};

use super::flat_layer::{centre, client, deciding, decision, edges, find, pointer};
use super::notices;
use super::touch::finger;

const MS: u64 = 1_000_000;

/// A creature and a land of the opponent's in the sample table, which lie on the mat, and the
/// card thrown.
const MAT: [ObjectId; 2] = [ObjectId(26), ObjectId(23)];
const CARD: ObjectId = ObjectId(10);

/// The sample table, and the same table after a throw at `MAT` that destroys its first card.
fn thrown(release: Release) -> [GameUpdate; 2] {
    let view = testing::ViewBuilder::sample().build();
    let object = |slot: ObjectId| view.objects[usize::from(slot.0)].clone();
    let mut gone = object(MAT[0]);
    gone.zone = ZoneName::Graveyard;
    let beats = vec![
        vec![Act::Throw {
            object: object(CARD),
            mat: MAT.to_vec(),
            release,
        }],
        vec![Act::Vanish {
            subject: Subject::Object { slot: gone.slot },
            from: ZoneName::Battlefield,
            why: Why::Destroy,
            object: Some(gone.clone()),
            at: None,
        }],
    ];
    notices::scripted(beats, |after| {
        after.view.battlefield.retain(|&slot| slot != MAT[0]);
        let owner = after.view.players.at_mut(gone.owner);
        owner.graveyard.push(MAT[0]);
        after.view.objects[usize::from(MAT[0].0)] = gone;
    })
}

/// How many cards the frame at `at` draws, and how many golden outlines.
fn drawn(client: &mut Client, at: u64) -> (usize, usize) {
    let frame = client.frame(at);
    let count = |material: Material, ring: bool| {
        (frame.draws.iter())
            .filter(|draw| draw.material == material as u8)
            .filter(|draw| !ring || draw.uv == color::GOLD.map(u16::from))
            .count()
    };
    (count(Material::Card, false), count(Material::Panel, true))
}

#[test]
fn a_watched_throw_shows_the_mat_the_flight_and_the_touched_cards_before_the_result() {
    // It comes to rest across the gap between the two cards.
    let release = Release {
        y: 7500,
        vy: -500,
        ..Release::default()
    };
    let (mut client, steps) = notices::client(thrown(release));
    let [(from, to), (destroyed, _)] = steps[..] else {
        panic!("{steps:?}")
    };
    assert!(destroyed >= to, "the result waits for the throw");
    let times = [from + 300 * MS, from + 800 * MS, to - 400 * MS, to];
    let [mat, flight, landing, (table, rings)] = times.map(|at| drawn(&mut client, at));
    // The two cards on the mat and the one thrown are drawn over the table.
    assert_eq!(mat, (table + 3, rings), "the mat before the throw");
    assert_eq!(flight, (table + 3, rings), "the flight");
    assert_eq!(landing, (table + 3, rings + 2), "the landing");
}

#[test]
fn the_player_who_threw_the_card_does_not_watch_it_again() {
    let (mut client, home) = mat();
    client.record();
    flick(&mut client, 600, home);
    finish(&mut client, 2300);
    let sent = clicks(&mut client);
    let [Click::Throw { release }] = sent.as_slice() else {
        panic!("{sent:?}")
    };
    let mut lasted = |at: u64| {
        let [_, after] = thrown(*release);
        client.handle(Input::Update(Box::new(after)));
        client.frame(at * MS);
        let steps = &client.history().last().expect("a script").steps;
        let lasted = steps[0].to - steps[0].from;
        client.frame((at + 5000) * MS);
        client.frame((at + 5001) * MS);
        lasted
    };
    assert_eq!(lasted(2400), 0);
    // Another throw let go in the same way is somebody else's.
    assert_eq!(lasted(9000), 2000 * MS);
}

fn mat() -> (Client, Vec2) {
    mat_in(client(), None)
}

fn mat_in(mut client: Client, practice: Option<u8>) -> (Client, Vec2) {
    let mut prompt = testing::prompt(
        Purpose::Throw,
        "",
        Vec::new(),
        ShapeBody::Throw {
            mat: vec![ObjectId(2)],
            columns: 1,
            sway: 42,
            practice,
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

/// Every command that would answer the prompt.
fn answers(client: &mut Client) -> Vec<SessionCommand> {
    std::iter::from_fn(|| client.next_command())
        .filter(|command| {
            matches!(
                command,
                SessionCommand::Click(_) | SessionCommand::Choose(_) | SessionCommand::Delegate(_)
            )
        })
        .collect()
}

fn press(client: &mut Client, at: u64, name: &str) {
    let frame = client.frame(at * MS);
    let point = centre(frame, find(frame, Role::Button, name));
    client.handle(pointer(Down, point));
    client.handle(pointer(Up, point));
    client.frame((at + 1) * MS);
}

/// A flick that turns the card over, begun at `at` milliseconds.
fn flick(client: &mut Client, at: u64, home: Vec2) {
    client.handle(pointer(Down, home));
    client.frame((at + 80) * MS);
    client.handle(pointer(Move, home));
    client.frame((at + 150) * MS);
    client.handle(pointer(Up, home - Vec2::Y * 170.0));
    client.frame((at + 160) * MS);
}

/// Runs the flight and its result out.
fn finish(client: &mut Client, at: u64) {
    client.frame(at * MS);
    client.frame((at + 1) * MS);
}

fn pickup_shown(client: &mut Client, at: u64) -> bool {
    let frame = client.frame(at * MS);
    frame
        .resolved
        .iter()
        .any(|item| item.role == Role::Button && frame.name(item.name) == "Flick to throw")
}

/// Where every card in the frame is drawn, and which way up.
fn cards(client: &mut Client, at: u64) -> Vec<[f32; 12]> {
    client
        .frame(at * MS)
        .draws
        .iter()
        .filter(|draw| draw.material == Material::Card as u8)
        .map(|draw| draw.model)
        .collect()
}

#[test]
fn practice_sends_nothing_stops_at_its_limit_and_leaves_the_real_throw() {
    let (mut client, home) = mat_in(client(), Some(3));
    press(&mut client, 600, "Practice (3)");
    for throw in 0..3 {
        let at = 1000 + throw * 2000;
        flick(&mut client, at, home);
        finish(&mut client, at + 1600);
    }
    // The fourth is refused: it is neither a practice throw nor, by surprise, the real one.
    assert!(!pickup_shown(&mut client, 7000));
    flick(&mut client, 7100, home);
    finish(&mut client, 9000);
    assert!(answers(&mut client).is_empty());

    press(&mut client, 9100, "Done practicing (0)");
    flick(&mut client, 9200, home);
    finish(&mut client, 11_000);
    assert!(matches!(
        answers(&mut client).as_slice(),
        [SessionCommand::Click(_)]
    ));
}

#[test]
fn a_practice_throw_cut_short_is_never_sent() {
    // Practice turned off while the card is in the air.
    let (mut client, home) = mat_in(client(), None);
    press(&mut client, 600, "Practice");
    flick(&mut client, 1000, home);
    press(&mut client, 1300, "Done practicing");
    finish(&mut client, 4000);
    assert!(answers(&mut client).is_empty());
    assert!(pickup_shown(&mut client, 4100));

    // The prompt closes while the card is in the air.
    press(&mut client, 4200, "Practice");
    flick(&mut client, 4300, home);
    client.handle(deciding(super::flat_layer::prompt("Pay {1}{U}")));
    finish(&mut client, 8000);
    assert!(answers(&mut client).is_empty());
}

#[test]
fn each_throw_sways_differently() {
    let (mut client, home) = mat_in(client(), None);
    press(&mut client, 600, "Practice");
    let held: Vec<_> = (0..3)
        .map(|throw| {
            let at = 1000 + throw * 4000;
            client.handle(pointer(Down, home));
            client.frame(at * MS);
            let card = cards(&mut client, at + 1000);
            client.handle(pointer(Up, home));
            finish(&mut client, at + 2800);
            card
        })
        .collect();
    assert_ne!(held[0], held[1]);
    assert_ne!(held[1], held[2]);
    assert_ne!(held[0], held[2]);
}

/// One throw by confirm: an aim one step to the left, then confirm held while the meter
/// climbs for half its period.
fn throws_by(event: impl Fn(Option<Nav>, NavPhase) -> DeviceInput) {
    let (mut client, _) = mat();
    client.handle(Input::Device(event(Some(Nav::Left), NavPhase::Down)));
    client.frame(700 * MS);
    client.handle(Input::Device(event(None, NavPhase::Down)));
    client.frame(1300 * MS);
    client.handle(Input::Device(event(None, NavPhase::Up)));
    client.frame(1310 * MS);
    assert!(answers(&mut client).is_empty());
    finish(&mut client, 3000);
    let [SessionCommand::Click(request)] = &answers(&mut client)[..] else {
        panic!("one throw")
    };
    let Click::Throw { release } = request.click else {
        panic!("{request:?}")
    };
    assert_eq!(release.vx, 0, "a throw goes straight away from the player");
    assert!((-2500..=-2450).contains(&release.vy), "{release:?}");
    assert!(land(release).turned_over());
    assert!(release.x < 0, "the aim moved left: {release:?}");
}

#[test]
fn a_controller_completes_a_throw() {
    throws_by(|direction, phase| {
        DeviceInput::Pad(match (direction, phase) {
            (Some(_), phase) => PadEvent::Move(PadMove {
                stick: PadStick::DPad,
                direction: PadDirection::Left,
                phase,
            }),
            (None, NavPhase::Up) => PadEvent::Up(PadButton::South),
            (None, _) => PadEvent::Down(PadButton::South),
        })
    });
}

#[test]
fn a_keyboard_completes_a_throw() {
    throws_by(|direction, phase| {
        DeviceInput::Key(Key {
            code: if direction.is_some() {
                KeyCode::ArrowLeft
            } else {
                KeyCode::Enter
            },
            phase: if phase == NavPhase::Up {
                KeyPhase::Up
            } else {
                KeyPhase::Down
            },
            // A modifier pressed mid-charge does not strand the meter.
            modifiers: Modifiers {
                shift: phase == NavPhase::Up,
                ..Modifiers::default()
            },
        })
    });
}

#[test]
fn losing_focus_while_the_meter_runs_throws_nothing() {
    let (mut client, _) = mat();
    let confirm = |phase| {
        Input::Device(DeviceInput::Key(Key {
            code: KeyCode::Enter,
            phase,
            modifiers: Modifiers::default(),
        }))
    };
    client.handle(confirm(KeyPhase::Down));
    client.frame(1000 * MS);
    client.handle(Input::Device(DeviceInput::Lifecycle(Lifecycle::Focused(
        false,
    ))));
    client.handle(confirm(KeyPhase::Up));
    finish(&mut client, 3000);
    assert!(answers(&mut client).is_empty());
    assert!(pickup_shown(&mut client, 3100));
}

#[test]
fn auto_throw_asks_the_agent_to_answer() {
    let (mut client, _) = mat();
    press(&mut client, 600, "Auto-throw");
    assert_eq!(answers(&mut client), [SessionCommand::Delegate(decision())]);
    assert!(!pickup_shown(&mut client, 700));
}

#[test]
fn with_reduced_motion_the_card_fades_and_does_not_tumble() {
    let (mut client, home) = mat();
    client.handle(Input::Device(DeviceInput::ReduceMotion(true)));
    flick(&mut client, 600, home);
    let early = cards(&mut client, 850);
    let late = cards(&mut client, 1100);
    // The same two cards, where it left the hand and where it rests, all flight long.
    assert_eq!(early, late);
}
