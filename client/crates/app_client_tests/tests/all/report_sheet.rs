//! The Report bug window over the out-of-game screens, in a window of the size the first report
//! of it came from. Its panel is flat paint, not a menu face, so the window opens a new sheet of
//! menu faces (`MenuFace::sheet`). Whether a face paints above that panel, and how high it stands
//! in the Enhanced shadow map, are in the frame's draw list, which the generic overlap and
//! reachability checks do not read: they read the element tree, where the window was always
//! above the screen. So these tests read the finished frame. The open dropdown list beneath the
//! window is covered by the reachability check on `bug-report-over-dropdown.story`.

use app_client::driver::Page;
use kit_frame::frame::Role;
use kit_ui::input::{KeyCode, Size};

use super::amethyst::home_at;
use super::flat_layer::{centre, find, pointer};
use kit_ui::input::PointerPhase;

fn page() -> Page {
    home_at(Size {
        width: 1728.0,
        height: 1117.0,
    })
}

/// Opens the report over the screen `page` shows and checks its text field. Its face paints
/// after the window's own panel, which once covered it over Settings, and it stands above every
/// face of the screen beneath, whose raised buttons once cast a dark shadow onto it over the
/// main menu.
fn check_report_field(page: &mut Page, screen: &str) {
    page.chord("Cmd+B");
    page.still();
    page.key(KeyCode::Space);
    page.still();
    page.set_looking(true);
    let frame = page.frame();
    let panel = find(frame, Role::Region, "Report bug");
    let field = frame.resolved[find(frame, Role::Field, "description")].id;
    let panel_end = (frame.owners.iter())
        .rposition(|&owner| owner as usize == panel)
        .expect("the report's panel paints");
    let (at, face) = (frame.menu_faces.iter().enumerate())
        .find(|(_, face)| face.id == field)
        .expect("the report's field has a menu face");
    assert!(
        face.paint.start as usize > panel_end,
        "over {screen}, the field's face paints at {:?}, beneath the panel's paint, which ends at {panel_end}",
        face.paint
    );
    let seats: Vec<f32> = frame.menu_seats().collect();
    let beneath = (frame.menu_faces.iter().zip(&seats))
        .filter(|(below, _)| below.sheet < face.sheet)
        .map(|(below, seat)| seat + below.elevation)
        .fold(0.0, f32::max);
    assert!(beneath > 0.0, "{screen} has raised faces");
    assert!(
        seats[at] >= beneath,
        "over {screen}, the field stands at {}, beneath a face of the screen at {beneath}",
        seats[at]
    );
}

#[test]
fn the_report_field_stands_above_the_main_menu() {
    check_report_field(&mut page(), "the main menu");
}

#[test]
fn the_report_field_stands_above_settings() {
    let mut page = page();
    page.press("button \"Settings\"");
    page.still();
    check_report_field(&mut page, "Settings");
}

/// A press in the report's text field takes focus and shows a caret, so it plays no press
/// ripple. Buttons and dropdowns on the same Amethyst surface keep theirs, which
/// `table_surfaces` covers for a button.
#[test]
fn pressing_the_report_field_plays_no_ripple() {
    let mut page = page();
    page.chord("Cmd+B");
    page.still();
    page.key(KeyCode::Space);
    page.still();
    page.set_looking(true);
    let frame = page.frame();
    let index = find(frame, Role::Field, "description");
    let id = frame.resolved[index].id;
    let at = centre(frame, index);
    let start = page.now();
    let client = page.client_mut();
    client.handle(pointer(PointerPhase::Down, at));
    for step in 1..=20_u64 {
        let frame = client.frame(start + step * 30_000_000);
        let face = frame
            .menu_faces
            .iter()
            .find(|face| face.id == id)
            .expect("the field keeps its face");
        assert!(face.ripple.is_none(), "the field rippled at step {step}");
    }
}
