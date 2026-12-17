//! Cmd+B reports a bug the same way on every screen and sheet: the region chooser comes up at
//! once, Space takes the whole window, and then the description field. Frame checks cannot
//! inspect what is sent to the host or replay its failure.
use super::{
    FIELD, Input, KeyCode, PointerPhase, Request, SIZE, SUBMIT, Vec2, mouse, open, requests,
    sample, saves,
};
use crate::amethyst::home;
use app_client::driver::{Duration, Page};
use kit_frame::frame::StateBits;
use kit_ui::input::{Nav, Rect};

const HINT: &str = "text \"Drag to select\"";

/// The menu's Settings page, opened from Home.
fn menu_settings() -> Page {
    let mut page = home();
    // Single Player, then Multiplayer, then Settings.
    page.nav(Nav::Down);
    page.nav(Nav::Down);
    page.nav(Nav::Confirm);
    page.still();
    page.find("text \"Auto Tap\"");
    page
}

/// Cmd+B, then Space, reaches the description field with the screen still under it, and
/// Escape closes the report without saving.
fn space_describes_and_escape_closes(page: &mut Page) {
    open(page);
    page.find(HINT);
    page.key(KeyCode::Space);
    page.still();
    page.find(FIELD);
    page.type_text(FIELD, "An unfinished thought.");
    page.key(KeyCode::Escape);
    page.still();
    assert!(page.try_find(FIELD).is_err());
    assert!(saves(page).is_empty());
}

#[test]
fn the_menu_report_chooses_a_region_at_once_and_keeps_a_failed_draft() {
    let mut page = home();
    open(&mut page);
    let freezes = requests(&mut page)
        .into_iter()
        .filter(|r| matches!(r, Request::FreezeFrame))
        .count();
    assert_eq!(freezes, 1);
    page.find(HINT);
    assert!(page.try_find("button \"Drag to select\"").is_err());
    // Drag across a live button in the captured image. Only the report
    // may see this press, even though the button is visible.
    let rect = page.find("button \"Single Player\"").rect();
    let from = Vec2::new(rect.x.ceil() + 10.0, rect.y.ceil() + 10.0);
    mouse(&mut page, PointerPhase::Down, from);
    mouse(&mut page, PointerPhase::Up, from + Vec2::new(400.0, 200.0));
    page.still();
    page.type_text(FIELD, "The label is clipped.");
    page.press("toggle \"AI play\"");
    page.press(SUBMIT);
    let sent = saves(&mut page);
    assert_eq!(
        sent,
        vec![Request::SaveBug {
            description: "The label is clipped.".into(),
            ai: true,
            region: Rect {
                x: from.x,
                y: from.y,
                width: 400.0,
                height: 200.0
            },
            window: SIZE,
        }]
    );
    page.give_input(Input::BugSaved(Err("The disk is full.".into())));
    page.still();
    page.find("text \"The disk is full.\"");
    assert_eq!(page.field("description").text, "The label is clipped.");
    page.chord("Cmd+Return");
    assert_eq!(saves(&mut page), sent);
    page.give_input(Input::BugSaved(Ok(())));
    page.still();
    assert_eq!(page.client_mut().handoff()["focus"], "Single Player");
}

#[test]
fn space_takes_the_whole_window_on_the_menu() {
    let mut page = home();
    space_describes_and_escape_closes(&mut page);
    page.find("button \"Single Player\"");
}

#[test]
fn ctrl_b_reports_from_the_menu() {
    let mut page = home();
    page.chord("Ctrl+B");
    page.still();
    page.find(HINT);
}

#[test]
fn a_report_from_menu_settings_captures_them_and_closes_back_to_them() {
    let mut page = menu_settings();
    open(&mut page);
    page.find("text \"Auto Tap\"");
    space_describes_and_escape_closes(&mut page);
    page.find("text \"Auto Tap\"");
    assert!(page.try_find("button \"Single Player\"").is_err());
}

#[test]
fn a_report_from_the_game_menu_closes_back_to_it() {
    let mut page = sample();
    page.press("button \"Menu\"");
    page.still();
    page.find("button \"Concede\"");
    open(&mut page);
    page.find("button \"Concede\"");
    space_describes_and_escape_closes(&mut page);
    page.find("button \"Concede\"");
    page.find("button \"Return to Game\"");
}

#[test]
fn a_report_from_the_settings_in_a_game_closes_back_to_them() {
    let mut page = sample();
    page.press("button \"Menu\"");
    page.still();
    page.press("button \"Settings\"");
    page.still();
    page.find("button \"Gameplay\"");
    open(&mut page);
    space_describes_and_escape_closes(&mut page);
    page.find("button \"Gameplay\"");
}

#[test]
fn cmd_b_reports_while_a_menu_field_is_being_edited() {
    let mut page = home();
    page.press("button \"About\"");
    page.still();
    page.press("button \"Developer Tools\"");
    page.still();
    page.give_input(Input::Recordings(vec!["sample".to_owned()]));
    page.key(KeyCode::T);
    page.still();
    page.type_text("field \"filter\"", "123");
    space_describes_and_escape_closes(&mut page);
    assert_eq!(page.field("filter").text, "123");
}

/// Opening the report while the pointer rests on a menu button keeps the button's hover
/// lighting in the frame the host takes its picture of: the button stays `HOVERED` and the
/// pointer's light still shines at the pointer, so a report can show a hover bug. The report
/// used to pause the menu's motion, which dropped the light and the rim glints.
#[test]
fn the_report_keeps_the_pointers_light_on_the_hovered_menu_button() {
    let mut page = home();
    let rect = page.find("button \"Single Player\"").rect();
    let at = Vec2::new(rect.x + rect.width / 2.0, rect.y + rect.height / 2.0);
    page.move_to(at);
    page.step(Duration::from_millis(200));
    assert_eq!(
        page.frame()
            .menu_light
            .expect("the pointer's light shines")
            .position,
        at
    );
    open(&mut page);
    page.step(Duration::from_millis(200));
    let hovered = page
        .find("button \"Single Player\"")
        .states()
        .has(StateBits::HOVERED);
    assert!(hovered, "the report cleared the button's hover");
    let light = page
        .frame()
        .menu_light
        .expect("the report dropped the pointer's light");
    assert_eq!(light.position, at);
}
