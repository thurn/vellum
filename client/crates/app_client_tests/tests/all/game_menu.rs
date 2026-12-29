//! The game menu: the card that the gear (desktop) and the Menu button (phone) open over a
//! game. Its actions and their order with and without an open decision, on a phone and after
//! the game is over; Concede's question; keyboard and controller travel; Escape, which puts the
//! question away before it closes the card; the table beneath it, which takes no press; and the
//! Settings card it opens, which is the main menu's and unwinds back to it.

use app_client::command::SessionCommand;
use app_client::driver::{Page, Recording};
use app_screens::screens::{game_menu, settings};
use glam::Vec2;
use kit_frame::frame::Role;
use kit_ui::element::Action;
use kit_ui::input::{
    Button, Input as Device, KeyCode, Modifiers, Nav, PadButton, PadEvent, Pointer, PointerKind,
    PointerPhase, Size,
};
use vellum_protocol::GameUpdate;
use vellum_protocol::ipc::FixtureMessage;
use vellum_protocol::protocol::{OutcomeView, Side, Status};
use vellum_protocol::testing::{ScriptBuilder, ViewBuilder};

use super::flat_layer::deciding;

const WIDE: Size = Size {
    width: 1600.0,
    height: 900.0,
};
const NARROW: Size = Size {
    width: 393.0,
    height: 759.0,
};

/// Every action the card can show, in the contract's order.
const ACTIONS: [&str; 5] = ["Return to Game", "Settings", "Log", "Report bug", "Concede"];

/// The sample table at rest, with the viewer deciding a mana payment when `decision`, or the
/// game over when `over`.
fn game(size: Size, decision: bool, over: bool) -> Page {
    let mut update = if decision {
        let app_client::Input::Update(update) = deciding(super::flat_layer::prompt("Pay {1}{U}"))
        else {
            unreachable!();
        };
        *update
    } else {
        let mut view = ViewBuilder::sample();
        view.script(ScriptBuilder::reset().build());
        view.update()
    };
    if over {
        update.view.status = Status::Over {
            outcome: OutcomeView::Draw,
        };
    }
    page_of(&update, size)
}

fn page_of(update: &GameUpdate, size: Size) -> Page {
    let mut page = Page::new(
        crate::test_data::data(),
        Recording(vec![FixtureMessage::game_update(update)]).into(),
        Side::YOU,
        size,
    )
    .expect("the recording plays");
    page.still();
    page
}

fn open(page: &mut Page) {
    page.press("button \"Menu\"");
    page.still();
}

/// The card's actions the page shows, in the order the frame lists them.
fn actions(page: &mut Page) -> Vec<String> {
    let frame = page.frame();
    let in_card = |mut at: u32| {
        while let Some(element) = frame.resolved.get(at as usize) {
            if frame.name(element.name) == app_screens::screens::game_menu::NAME {
                return true;
            }
            at = element.parent;
        }
        false
    };
    (frame.resolved.iter())
        .filter(|element| element.role == Role::Button && in_card(element.parent))
        .map(|element| frame.name(element.name).to_owned())
        .filter(|name| ACTIONS.contains(&name.as_str()))
        .collect()
}

fn shown(page: &mut Page, locator: &str) -> bool {
    page.try_find(locator).is_ok()
}

#[test]
fn the_gear_opens_the_actions_in_order() {
    let mut page = game(WIDE, true, false);
    open(&mut page);
    page.find("text \"Menu\"");
    assert_eq!(
        actions(&mut page),
        ["Return to Game", "Settings", "Concede"]
    );
    page.assert_focus("Return to Game");
}

#[test]
fn without_a_decision_the_card_lists_the_same_actions() {
    let mut page = game(WIDE, false, false);
    page.client_mut().set_build_commit("abcd123456789");
    open(&mut page);
    page.find("text \"abcd123\"");
    assert_eq!(
        actions(&mut page),
        ["Return to Game", "Settings", "Concede"]
    );
}

#[test]
fn a_compact_window_adds_the_log_and_the_bug_report() {
    let mut page = game(NARROW, true, false);
    open(&mut page);
    assert_eq!(actions(&mut page), ACTIONS);
}

#[test]
fn once_the_game_is_over_concede_is_gone() {
    let mut page = game(WIDE, false, true);
    // The result screen stands over the table; the menu opens over a game that goes on to be
    // watched as well.
    (page.client_mut()).dispatch(&Action::new(game_menu::Message::Open));
    page.still();
    assert_eq!(actions(&mut page), ["Return to Game", "Settings"]);
}

#[test]
fn the_foot_shows_the_short_commit() {
    let mut page = game(WIDE, false, false);
    (page.client_mut()).dispatch(&Action::new(settings::Message::Build("0123456789abcdef")));
    open(&mut page);
    page.find("text \"0123456\"");
}

#[test]
fn concede_asks_first_and_closing_the_card_puts_the_question_away() {
    let concessions = |page: &mut Page| {
        (page.take_commands().iter())
            .filter(|command| matches!(command, SessionCommand::Concede(_)))
            .count()
    };
    let mut page = game(WIDE, false, false);
    open(&mut page);
    page.press("button \"Concede\"");
    page.still();
    // A first press, perhaps a slip, only asks, and the safe answer takes the focus.
    assert_eq!(concessions(&mut page), 0);
    page.find("text \"Confirm Concede\"");
    page.assert_focus("Back");
    page.press("button \"Back\"");
    page.still();
    assert!(shown(&mut page, "button \"Return to Game\""));

    page.press("button \"Concede\"");
    page.still();
    page.key(KeyCode::Escape);
    page.key(KeyCode::Escape);
    page.still();
    assert!(
        !shown(&mut page, "button \"Return to Game\""),
        "the card closed"
    );
    open(&mut page);
    assert!(!shown(&mut page, "text \"Confirm Concede\""));
}

#[test]
fn the_question_s_concede_concedes_and_closes_the_card() {
    use super::flat_layer::{centre, client, find, pointer};
    let press = |client: &mut app_client::Client, name: &str| {
        let frame = client.frame(1);
        let at = centre(frame, find(frame, Role::Button, name));
        client.handle(pointer(PointerPhase::Down, at));
        client.handle(pointer(PointerPhase::Up, at));
    };
    let mut client = client();
    client.handle(deciding(super::flat_layer::prompt("Pay {1}{U}")));
    press(&mut client, "Menu");
    press(&mut client, "Concede");
    press(&mut client, "Concede");
    let concessions = std::iter::from_fn(|| client.next_command())
        .filter(|command| matches!(command, SessionCommand::Concede(_)))
        .count();
    assert_eq!(concessions, 1);
    let frame = client.frame(1);
    assert!(
        !(frame.resolved.iter()).any(|element| frame.name(element.name) == "Return to Game"),
        "the card closed"
    );
}

#[test]
fn escape_puts_the_question_away_before_it_closes_the_card() {
    let mut page = game(WIDE, false, false);
    open(&mut page);
    page.press("button \"Concede\"");
    page.still();
    page.key(KeyCode::Escape);
    page.still();
    assert!(!shown(&mut page, "text \"Confirm Concede\""));
    assert!(shown(&mut page, "button \"Return to Game\""));
    page.key(KeyCode::Escape);
    page.still();
    assert!(!shown(&mut page, "button \"Return to Game\""));
    assert!(shown(&mut page, "button \"Menu\""));
}

#[test]
fn escape_opens_the_card_when_nothing_else_is_open_and_closes_it() {
    let mut page = game(WIDE, false, false);
    assert!(!shown(&mut page, "button \"Return to Game\""));
    page.key(KeyCode::Escape);
    page.still();
    assert!(shown(&mut page, "button \"Return to Game\""));
    page.key(KeyCode::Escape);
    page.still();
    assert!(!shown(&mut page, "button \"Return to Game\""));
}

#[test]
fn the_controller_cancel_unwinds_as_escape_does() {
    let mut page = game(WIDE, false, false);
    open(&mut page);
    page.press("button \"Concede\"");
    page.still();
    page.nav(Nav::Cancel);
    page.still();
    assert!(shown(&mut page, "button \"Return to Game\""));
    page.nav(Nav::Cancel);
    page.still();
    assert!(!shown(&mut page, "button \"Return to Game\""));
}

#[test]
fn arrows_and_the_controller_travel_through_the_actions() {
    let mut page = game(NARROW, true, false);
    open(&mut page);
    page.assert_focus("Return to Game");
    for name in &ACTIONS[1..] {
        page.key(KeyCode::ArrowDown);
        page.assert_focus(name);
    }
    for name in ACTIONS[..ACTIONS.len() - 1].iter().rev() {
        page.nav(Nav::Up);
        page.assert_focus(name);
    }
    page.nav(Nav::Down);
    page.assert_focus("Settings");
    page.pad(PadEvent::Down(PadButton::South));
    page.pad(PadEvent::Up(PadButton::South));
    page.assert_focus("Auto Tap");
    // Closing Settings returns to the card, with the focus on Settings.
    page.key(KeyCode::Escape);
    page.still();
    page.find("button \"Return to Game\"");
    page.assert_focus("Settings");
}

#[test]
fn a_press_on_the_table_beneath_the_card_does_nothing() {
    let mut page = game(NARROW, true, false);
    let card = {
        let frame = page.frame();
        let index = (frame.resolved.iter())
            .position(|element| element.role == Role::Card)
            .expect("the table shows a card");
        super::flat_layer::centre(frame, index)
    };
    open(&mut page);
    page.take_commands();
    for phase in [PointerPhase::Down, PointerPhase::Up] {
        page.give_input(app_client::Input::Device(Device::Pointer(Pointer {
            id: 0,
            kind: PointerKind::Touch,
            phase,
            position: Vec2::new(card.x, card.y),
            button: Button::Primary,
            wheel: Vec2::ZERO,
            modifiers: Modifiers::default(),
        })));
    }
    page.still();
    assert!(page.take_commands().is_empty());
    assert!(shown(&mut page, "button \"Return to Game\""));
    // Space, the priority shortcut, presses nothing while the card is open.
    page.key(KeyCode::Space);
    page.still();
    assert!(page.take_commands().is_empty());
}

#[test]
fn the_settings_shortcut_opens_settings_off_the_game_screen() {
    let mut page = game(WIDE, false, false);
    (page.client_mut()).dispatch(&Action::new(app_screens::screens::start::Message::Open(
        app_screens::screens::Screen::Start,
    )));
    (page.client_mut()).dispatch(&Action::new(settings::Message::Open));
    page.still();
    assert!(!shown(&mut page, "button \"Concede\""));
    assert!(!shown(&mut page, "button \"Return to Game\""));
}

/// The Settings view built for a screen, with the same settings and window.
fn settings_view(screen: app_screens::screens::Screen) -> kit_ui::element::Element {
    use app_screens::screens::settings::{Inputs, Layout, SettingsSheet, State};
    use kit_scene::Feature;
    let data = crate::test_data::data();
    let window = game_table::table::Window {
        size: WIDE,
        ..game_table::table::Window::default()
    };
    SettingsSheet::view(
        &State::default(),
        Inputs {
            window,
            words: game_table::words::english(),
            screen,
            settings: app_screens::settings::Settings::default().screen(),
            layout: Layout::new(game_table::profiles::Profile::for_window(
                &data.profiles,
                window,
            )),
            data: std::sync::Arc::clone(&data),
            input: kit_scene::rebinds::Overrides::default(),
            input_section: settings::InputSectionState::default(),
            mac: true,
            handheld: false,
        },
    )
}

#[test]
fn module_menu_settings_omit_the_empty_modules_section() {
    // Mode descriptors are choices for one game. Only background modules have settings.
    fn contains(element: &kit_ui::element::Element, name: &str) -> bool {
        element.name.eq_ignore_ascii_case(name)
            || element
                .text
                .as_ref()
                .is_some_and(|text| text.eq_ignore_ascii_case(name))
            || element.children.iter().any(|child| contains(child, name))
    }
    let card = settings_view(app_screens::screens::Screen::Start);
    assert!(contains(&card, "Gameplay"));
    assert!(!contains(&card, "Modules"));
}

#[test]
fn settings_in_a_game_is_the_main_menu_s_card() {
    use app_screens::screens::Screen;
    assert_eq!(settings_view(Screen::Game), settings_view(Screen::Start));
    // The client draws that card in a game.
    let mut page = game(WIDE, false, false);
    open(&mut page);
    page.press("button \"Settings\"");
    page.still();
    page.find("region \"menu body\"");
    page.assert_focus("Auto Tap");
    assert!(!shown(&mut page, "button \"Gameplay\""));
    for name in ["Concede", "Return to Game"] {
        assert!(!shown(&mut page, &format!("button \"{name}\"")), "{name}");
    }
}

/// The settings the client last asked the host to save, if it asked.
fn saved(page: &mut Page) -> Option<app_client::settings::Settings> {
    std::iter::from_fn(|| page.client_mut().next_request())
        .filter_map(|request| match request {
            app_client::command::Request::SaveSettings(settings) => Some(settings),
            _ => None,
        })
        .last()
}

#[test]
fn a_dropdown_changed_by_keyboard_in_a_game_unwinds_back_to_the_game_menu() {
    use app_client::settings::Graphics;
    let mut page = game(WIDE, true, false);
    open(&mut page);
    page.key(KeyCode::ArrowDown);
    page.assert_focus("Settings");
    page.key(KeyCode::Enter);
    page.assert_focus("Auto Tap");
    page.key(KeyCode::Tab);
    page.assert_focus("Quality Level");
    // Automatic, then Baseline.
    page.key(KeyCode::Enter);
    page.key(KeyCode::ArrowDown);
    page.assert_focus("Baseline");
    page.key(KeyCode::Enter);
    page.assert_focus("Quality Level");
    assert_eq!(saved(&mut page).unwrap().graphics, Graphics::Baseline);
    // The host changes the tier at once, and the card stays open where it was.
    page.give_input(app_client::Input::Device(Device::Tier(
        kit_ui::input::Tier::Baseline,
    )));
    page.assert_focus("Quality Level");
    // The first cancel closes the open list, the second Settings.
    page.key(KeyCode::Enter);
    page.assert_focus("Baseline");
    page.key(KeyCode::Escape);
    page.assert_focus("Quality Level");
    assert!(saved(&mut page).is_none());
    page.nav(Nav::Cancel);
    page.assert_focus("Settings");
    page.find("button \"Return to Game\"");
    // A third closes the game menu.
    page.nav(Nav::Cancel);
    page.still();
    assert!(!shown(&mut page, "button \"Return to Game\""));
    assert!(shown(&mut page, "button \"Menu\""));
}

#[test]
fn escape_cancels_a_binding_capture_before_it_closes_settings() {
    let mut page = game(WIDE, false, false);
    open(&mut page);
    page.press("button \"Settings\"");
    page.key_to(KeyCode::Tab, "Move up (Keyboard)");
    page.assert_focus("Move up (Keyboard)");
    page.key(KeyCode::Enter);
    page.still();
    page.find("button \"Move up (Keyboard)\" > text \"Press a key\"");
    page.key(KeyCode::Escape);
    page.still();
    assert!(!shown(&mut page, "text \"Press a key\""));
    page.assert_focus("Move up (Keyboard)");
    page.key(KeyCode::Escape);
    page.assert_focus("Settings");
}

fn resized(page: &mut Page, size: Size) {
    page.resize(game_table::table::Window {
        size,
        ..game_table::table::Window::default()
    });
    page.still();
}

/// A button's height and the type size of its label.
fn lettering(page: &mut Page, name: &str) -> (f32, f32) {
    let frame = page.frame();
    let index = super::flat_layer::find(frame, Role::Button, name);
    let line = (frame.lines.iter())
        .find(|line| line.element as usize == index)
        .expect("the button has a label");
    let size = line.size;
    let height = page.find(&format!("button \"{name}\"")).rect().height;
    (height, size)
}

#[test]
fn the_actions_are_the_size_of_the_main_menu_s_buttons() {
    for (width, height) in [
        (2560.0, 1440.0),
        (1180.0, 820.0),
        (393.0, 759.0),
        (780.0, 360.0),
    ] {
        let size = Size { width, height };
        let mut home = super::amethyst::home_at(size);
        resized(&mut home, size);
        let expected = lettering(&mut home, "Settings");
        let mut page = game(size, false, false);
        resized(&mut page, size);
        open(&mut page);
        for name in ["Return to Game", "Settings", "Concede"] {
            let shown = lettering(&mut page, name);
            assert!(
                (shown.0 - expected.0).abs() <= 1.0 && (shown.1 - expected.1).abs() <= 1.0,
                "{width}x{height} {name}: {shown:?}, main menu {expected:?}"
            );
        }
    }
}

#[test]
fn a_compact_window_reaches_every_action_clear_of_the_build_number() {
    for (width, height) in [(393.0, 759.0), (780.0, 360.0)] {
        let mut page = game(Size { width, height }, true, false);
        page.client_mut().set_build_commit("abcd123456789");
        open(&mut page);
        for (step, name) in ACTIONS.iter().enumerate() {
            if step > 0 {
                page.key(KeyCode::ArrowDown);
                page.still();
            }
            page.assert_focus(name);
            let button = page.find(&format!("button \"{name}\"")).rect();
            let foot = page.find("text \"abcd123\"").rect();
            assert!(button.height >= 40.0, "{width} {name}: {button:?}");
            assert!(
                button.y + button.height <= foot.y,
                "{width} {name}: {button:?} over {foot:?}"
            );
        }
    }
}
