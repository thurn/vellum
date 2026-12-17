//! The lit HUD buttons over the table in Enhanced (`Element::table_surface`), which have no menu
//! card under them: a hovered one rises and a held one sinks, and only the pointer's light and a
//! press's ripple light them. Nothing glints on a timer and no motes drift beside them.

use app_client::Client;
use app_client::Input;
use glam::Vec2;
use kit_frame::frame::{Frame, Material, MenuFace, Role, StateBits};
use kit_ui::input::{Input as DeviceInput, PointerPhase, Tier};

use super::flat_layer::{centre, client, deciding, find, pointer, prompt};

const MS: u64 = 1_000_000;
/// The window of `flat_layer::client`, in logical points.
const WIDTH: f32 = 1440.0;
const HEIGHT: f32 = 900.0;

/// A client in `tier` deciding a mana payment, whose bar holds Auto Pay (primary) and Cancel.
pub(super) fn paying(tier: Tier) -> Client {
    let mut client = client();
    client.set_looking(true);
    client.handle(Input::Device(DeviceInput::Tier(tier)));
    client.handle(deciding(prompt("Pay {1}{U}")));
    client.frame(0);
    client.frame(500 * MS);
    client
}

fn face<'a>(frame: &'a Frame, name: &str) -> &'a MenuFace {
    let id = frame.resolved[find(frame, Role::Button, name)].id;
    frame
        .menu_faces
        .iter()
        .find(|face| face.id == id)
        .unwrap_or_else(|| panic!("{name} has no lit face"))
}

/// Each mote is three consecutive round panels: a halo four times the dot's size, a halo twice
/// its size, then the dot. Gives each dot's centre.
pub(super) fn motes(frame: &Frame) -> Vec<Vec2> {
    let panels = frame
        .draws
        .iter()
        .copied()
        .filter(|draw| draw.material == Material::Panel as u8)
        .collect::<Vec<_>>();
    panels
        .windows(3)
        .filter(|trio| {
            let dot = trio[2].params[0];
            dot < 3.0
                && (trio[1].params[0] - 2.0 * dot).abs() < 1e-3
                && (trio[0].params[0] - 4.0 * dot).abs() < 1e-3
        })
        .map(|trio| {
            // Back from the table's space to window points, through the camera.
            let model = trio[2].model;
            let at = frame.view_projection * glam::Vec4::new(model[3], model[7], model[11], 1.0);
            let ndc = at.truncate().truncate() / at.w;
            Vec2::new(
                f32::midpoint(ndc.x, 1.0) * WIDTH,
                f32::midpoint(1.0, -ndc.y) * HEIGHT,
            )
        })
        .collect()
}

#[test]
fn hud_buttons_over_an_enhanced_table_move_and_light_only_for_the_pointer() {
    let mut client = paying(Tier::Enhanced);
    let frame = client.frame(600 * MS);
    let rest = face(frame, "Cancel").elevation;
    assert!(frame.menu_faces.iter().all(|face| face.bare));
    assert!(frame.ambient_motion);
    let at = centre(frame, find(frame, Role::Button, "Cancel"));

    client.handle(pointer(PointerPhase::Move, at));
    client.frame(700 * MS);
    let hovered = client.frame(1_000 * MS);
    assert!(
        face(hovered, "Cancel").elevation > rest,
        "a hovered face rises"
    );
    assert!(hovered.menu_light.is_some(), "the pointer lights the bar");

    client.handle(pointer(PointerPhase::Down, at));
    client.frame(1_010 * MS);
    let held = client.frame(1_300 * MS);
    assert!(face(held, "Cancel").elevation < rest, "a held face sinks");
    assert!(
        face(held, "Cancel").ripple.is_some(),
        "a press spreads light"
    );

    // Released with the pointer off the bar, nothing lights or moves a face on a timer. Over
    // thirteen seconds, longer than the longest period of the timed rim glint these faces once
    // had, every face stays at rest with no ripple and no motes beside it.
    let away = Vec2::new(at.x, at.y - 300.0);
    client.handle(pointer(PointerPhase::Up, at));
    client.handle(pointer(PointerPhase::Move, away));
    client.frame(1_400 * MS);
    let settled = client.frame(3_000 * MS);
    let rest = settled
        .menu_faces
        .iter()
        .map(|face| (face.id, face.elevation))
        .collect::<Vec<_>>();
    for step in 0..260_u64 {
        let frame = client.frame(3_050 * MS + step * 50 * MS);
        let now = frame
            .menu_faces
            .iter()
            .map(|face| (face.id, face.elevation))
            .collect::<Vec<_>>();
        assert_eq!(now, rest, "a face moved at step {step}");
        assert!(frame.menu_faces.iter().all(|face| face.ripple.is_none()));
        assert_eq!(motes(frame), Vec::<Vec2>::new(), "motes at step {step}");
    }
}

#[test]
fn a_press_that_slides_off_a_hud_button_cancels_and_the_face_returns_to_rest() {
    let mut client = paying(Tier::Enhanced);
    let frame = client.frame(600 * MS);
    let rest = face(frame, "Cancel").elevation;
    let at = centre(frame, find(frame, Role::Button, "Cancel"));
    let away = Vec2::new(at.x, at.y - 300.0);
    while client.next_command().is_some() {}

    client.handle(pointer(PointerPhase::Move, at));
    client.handle(pointer(PointerPhase::Down, at));
    client.frame(700 * MS);
    let held = client.frame(900 * MS);
    assert!(face(held, "Cancel").state.has(StateBits::HELD));
    client.handle(pointer(PointerPhase::Move, away));
    client.handle(pointer(PointerPhase::Up, away));
    client.frame(1_000 * MS);
    assert!(
        client.next_command().is_none(),
        "the slide cancelled the press"
    );
    let settled = client.frame(2_000 * MS);
    let cancel = face(settled, "Cancel");
    assert!(!cancel.state.has(StateBits::HELD) && !cancel.state.has(StateBits::HOVERED));
    assert!(
        (cancel.elevation - rest).abs() < 1e-3,
        "the face returns to rest: {} against {rest}",
        cancel.elevation
    );
}
