//! The frame checks can see both binding columns. These tests also need
//! to inspect saved overrides and where the next physical event goes.

use super::{focused, page, saved};
use app_client::driver::Page;
use kit_ui::input::{KeyCode, Nav, PadButton, PadEvent};

fn input(page: &mut Page) {
    for _ in 0..40 {
        page.key(KeyCode::Tab);
        page.still();
        if page.client_mut().handoff()["focus"] == "Move up (Keyboard)" {
            break;
        }
    }
    focused(page, "Move up (Keyboard)");
}

fn keyboard(page: &mut Page) {
    input(page);
}

fn cell(page: &mut Page, action: &str, value: &str) {
    page.still();
    page.find(&format!("button \"{action}\" > text \"{value}\""));
}

/// A bound controller button is drawn as its icon, named by the button.
fn pad_cell(page: &mut Page, action: &str, value: &str) {
    page.still();
    page.find(&format!("button \"{action}\" > icon \"{value}\""));
}

#[test]
fn the_input_list_remembers_a_new_binding_after_settings_reopens() {
    let mut page = page();
    keyboard(&mut page);
    page.nav(Nav::Confirm);
    cell(&mut page, "Move up (Keyboard)", "Press a key");
    page.pad(PadEvent::Down(PadButton::RightShoulder));
    page.pad(PadEvent::Up(PadButton::RightShoulder));
    page.nav(Nav::Down);
    focused(&mut page, "Move up (Keyboard)");
    page.key(KeyCode::K);
    cell(&mut page, "Move up (Keyboard)", "K");
    assert_eq!(
        saved(&mut page).unwrap().input.keyboard["move_up"].as_deref(),
        Some("K")
    );
    page.nav(Nav::Cancel);
    focused(&mut page, "Settings");
    page.nav(Nav::Confirm);
    focused(&mut page, "Auto Tap");
    keyboard(&mut page);
    cell(&mut page, "Move up (Keyboard)", "K");
    // The saved K now moves the focus up one row, to the row above the bindings.
    page.key(KeyCode::K);
    focused(&mut page, "Send gameplay logs");
}

#[test]
fn a_binding_conflict_can_be_cancelled_then_confirmed_and_reset() {
    let mut page = page();
    keyboard(&mut page);
    for cancel in [true, false] {
        page.nav(Nav::Confirm);
        page.key(KeyCode::ArrowDown);
        focused(&mut page, "Move up (Keyboard)");
        page.find("text \"Move down uses ArrowDown. Press again to take it.\"");
        assert!(saved(&mut page).is_none());
        page.key(KeyCode::Tab);
        focused(&mut page, "Move up (Keyboard)");
        if cancel {
            page.key(KeyCode::Escape);
            focused(&mut page, "Move up (Keyboard)");
            assert!(saved(&mut page).is_none());
        }
    }
    page.nav(Nav::Confirm);
    cell(&mut page, "Move up (Keyboard)", "ArrowDown");
    let settings = saved(&mut page).unwrap();
    assert_eq!(settings.input.keyboard["move_down"], None);
    page.nav(Nav::Down);
    cell(&mut page, "Move down (Keyboard)", "None");
    page.nav(Nav::NextGroup);
    page.still();
    assert_eq!(page.client_mut().handoff()["focus"], "close");
    page.nav(Nav::PreviousGroup);
    focused(&mut page, "Move up (Keyboard)");
    for _ in 0..400 {
        page.still();
        if page.client_mut().handoff()["focus"] == "Reset" {
            break;
        }
        page.nav(Nav::Down);
    }
    focused(&mut page, "Reset");
    page.nav(Nav::Confirm);
    let reset = saved(&mut page).unwrap();
    assert!(reset.input.keyboard.is_empty() && reset.input.controller.is_empty());
    page.still();
    page.find("text \"Bindings reset.\"");
}

#[test]
fn controller_capture_ignores_navigation_and_releases_on_disconnect() {
    let mut page = page();
    keyboard(&mut page);
    page.nav(Nav::Right);
    focused(&mut page, "Move up (Controller)");
    page.nav(Nav::Confirm);
    page.key(KeyCode::Tab);
    page.nav(Nav::Left);
    cell(&mut page, "Move up (Controller)", "Press a button");
    page.pad(PadEvent::Disconnected);
    focused(&mut page, "Move up (Controller)");
    pad_cell(&mut page, "Move up (Controller)", "D-pad up");
    assert!(saved(&mut page).is_none());
    page.pad(PadEvent::Connected);
    page.nav(Nav::Confirm);
    page.pad(PadEvent::Down(PadButton::Select));
    page.pad(PadEvent::Up(PadButton::Select));
    pad_cell(&mut page, "Move up (Controller)", "View");
    assert_eq!(
        saved(&mut page).unwrap().input.controller["move_up"].as_deref(),
        Some("select")
    );
}
