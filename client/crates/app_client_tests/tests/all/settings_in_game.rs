//! Settings over a game, the main menu's Settings card that the game menu opens: what a change
//! made there does to the game, the sliders that save a level, the FPS monitor it turns on, the
//! information cards, and the mouse's Back button that closes it. The card's own navigation is
//! tested from the main menu in `settings_menu`, and its unwinding back to the game menu in
//! `game_menu`.

use app_client::Client;
use app_client::command::Request;
use app_screens::screens::settings::Message as SettingsMessage;
use kit_ui::element::Action;
use kit_ui::input::Input as DeviceInput;

use app_client::Input;
use glam::Vec2;
use kit_frame::frame::{Role, StateBits};
use kit_ui::input::{Key, KeyCode, KeyPhase, Modifiers, PointerPhase};

use super::flat_layer::{centre, client, deciding, edges, find, pointer, prompt};

/// The names of the buttons and sliders the client's latest frame shows.
fn controls(client: &mut Client) -> Vec<String> {
    let frame = client.frame(1);
    frame
        .resolved
        .iter()
        .filter(|element| matches!(element.role, Role::Button | Role::Slider | Role::Toggle))
        .map(|element| frame.name(element.name).to_owned())
        .collect()
}

/// Scrolls the card's body until the control of `role` named `name` is in view, when it is one
/// of its rows.
fn reveal(client: &mut Client, role: Role, name: &str) {
    for _ in 0..40 {
        let frame = client.frame(1);
        let index = find(frame, role, name);
        let target = centre(frame, index);
        let Some(body) =
            (frame.resolved.iter()).position(|element| frame.name(element.name) == "menu body")
        else {
            break;
        };
        let (_, top, _, bottom) = edges(frame, body);
        if frame.resolved[index].interactive && target.y <= bottom - 4.0 && target.y >= top + 4.0 {
            break;
        }
        let mut wheel = pointer(PointerPhase::Wheel, centre(frame, body));
        if let Input::Device(DeviceInput::Pointer(pointer)) = &mut wheel {
            pointer.wheel = Vec2::new(0.0, if target.y > bottom { -80.0 } else { 80.0 });
        }
        client.handle(wheel);
    }
}

/// Presses the control of `role` named `name`, first scrolling it into view.
fn click(client: &mut Client, role: Role, name: &str) {
    reveal(client, role, name);
    let frame = client.frame(1);
    let at = centre(frame, find(frame, role, name));
    client.handle(pointer(PointerPhase::Down, at));
    client.handle(pointer(PointerPhase::Up, at));
}

/// Opens Settings in a game: the gear opens the game menu, whose Settings opens the card.
fn open_settings(client: &mut Client) {
    click(client, Role::Button, "Menu");
    click(client, Role::Button, "Settings");
}

fn in_game() -> Client {
    let mut client = client();
    client.handle(deciding(prompt("Pay {1}{U}")));
    client
}

/// The settings the client last asked to save, if it asked.
fn saved(client: &mut Client) -> Option<app_client::settings::Settings> {
    std::iter::from_fn(|| client.next_request())
        .filter_map(|request| match request {
            Request::SaveSettings(settings) => Some(settings),
            _ => None,
        })
        .last()
}

#[test]
fn info_card_toggles_with_pointer_and_keyboard() {
    let mut client = in_game();
    open_settings(&mut client);
    let visible = |client: &mut Client| {
        let frame = client.frame(1);
        frame
            .resolved
            .iter()
            .any(|element| frame.name(element.name) == "Send crash reports info card")
    };
    assert!(!visible(&mut client));
    click(&mut client, Role::Button, "Send crash reports info");
    assert!(visible(&mut client));
    click(&mut client, Role::Button, "Send crash reports info");
    assert!(!visible(&mut client));
    // The information button stands to the right of its setting.
    let focused = |client: &mut Client| {
        let frame = client.frame(1);
        (frame.resolved.iter())
            .find(|element| element.state.has(StateBits::FOCUSED))
            .map(|element| frame.name(element.name).to_owned())
    };
    // The card acts on a key's release.
    let key = |client: &mut Client, code| {
        for phase in [KeyPhase::Down, KeyPhase::Up] {
            client.handle(Input::Device(DeviceInput::Key(Key {
                code,
                phase,
                modifiers: Modifiers::default(),
            })));
        }
    };
    // Reopened by keyboard, Settings starts at Auto Tap. Tab steps by section: Graphics,
    // Accessibility, Audio, then Language and Privacy.
    key(&mut client, KeyCode::Escape);
    key(&mut client, KeyCode::Enter);
    assert_eq!(focused(&mut client).as_deref(), Some("Auto Tap"));
    for _ in 0..4 {
        key(&mut client, KeyCode::Tab);
    }
    key(&mut client, KeyCode::ArrowDown);
    assert_eq!(focused(&mut client).as_deref(), Some("Send crash reports"));
    key(&mut client, KeyCode::ArrowRight);
    assert_eq!(
        focused(&mut client).as_deref(),
        Some("Send crash reports info")
    );
    // Opened by keyboard, the card takes the focus on its link. Escape closes the card and
    // gives the focus back.
    key(&mut client, KeyCode::Enter);
    assert!(visible(&mut client));
    assert_eq!(focused(&mut client).as_deref(), Some("Privacy Policy"));
    key(&mut client, KeyCode::Escape);
    assert!(!visible(&mut client));
    assert_eq!(
        focused(&mut client).as_deref(),
        Some("Send crash reports info")
    );
}

/// Opens Settings and drags the slider `name` from `from` points inside its track (from the
/// right end when negative) to `to`, a fraction of the way along it. Returns the requests the
/// drag made.
fn drag(client: &mut Client, name: &str, from: f32, to: f32) -> Vec<Request> {
    open_settings(client);
    reveal(client, Role::Slider, name);
    while client.next_request().is_some() {}
    let frame = client.frame(1);
    let slider = find(frame, Role::Slider, name);
    let (left, _, right, _) = edges(frame, slider);
    let y = centre(frame, slider).y;
    let start = if from < 0.0 {
        right + from
    } else {
        left + from
    };
    let end = Vec2::new(left + (right - left) * to, y);
    client.handle(pointer(PointerPhase::Down, Vec2::new(start, y)));
    client.handle(pointer(PointerPhase::Move, end));
    client.handle(pointer(PointerPhase::Up, end));
    std::iter::from_fn(|| client.next_request()).collect()
}

#[test]
fn dragging_the_music_slider_saves_the_new_level() {
    let mut client = in_game();
    // The right end of the track is level 100; the music starts at 35.
    let requests = drag(&mut client, "Music", 20.0, 1.0);
    let saved = requests.iter().rev().find_map(|request| match request {
        Request::SaveSettings(settings) => Some(settings.music),
        _ => None,
    });
    assert_eq!(saved, Some(100));
}

#[test]
fn dragging_the_master_slider_saves_the_level_and_sends_it_to_the_audio() {
    let mut client = in_game();
    // The master starts at 100, so drag to the middle of the track.
    let requests = drag(&mut client, "Master", -20.0, 0.5);
    let saved = requests.iter().rev().find_map(|request| match request {
        Request::SaveSettings(settings) => Some(settings.master),
        _ => None,
    });
    let saved = saved.expect("the slider saved");
    assert!((30..=70).contains(&saved), "{saved}");
    let sent = requests.iter().rev().find_map(|request| match request {
        Request::Audio { master, .. } => Some(*master),
        _ => None,
    });
    assert_eq!(sent, Some(saved));
}

#[test]
fn the_quality_level_shows_the_saved_value() {
    use app_client::settings::{Graphics, Setting};
    let mut client = in_game();
    client.dispatch(&Action::new(SettingsMessage::Change(Setting::Graphics(
        Graphics::Baseline,
    ))));
    open_settings(&mut client);
    let frame = client.frame(1);
    let field = find(frame, Role::Button, "Quality Level");
    let mut shown = (frame.resolved.iter()).enumerate().filter(|(_, element)| {
        element.role == Role::Text && frame.name(element.name) == "Baseline"
    });
    assert!(
        shown.any(|(mut at, _)| {
            while let Some(element) = frame.resolved.get(at) {
                if at == field {
                    return true;
                }
                at = element.parent as usize;
                if at == 0 {
                    break;
                }
            }
            false
        }),
        "the field shows Baseline"
    );
}

#[test]
fn the_fps_setting_shows_a_passive_readout_and_saves_both_states() {
    let mut client = in_game();
    let monitor = |client: &mut Client| {
        let frame = client.frame(1);
        frame.resolved.iter().find_map(|element| {
            (element.role == Role::Region && frame.name(element.name) == "FPS monitor")
                .then_some(element.state)
        })
    };
    assert!(monitor(&mut client).is_none());
    open_settings(&mut client);
    click(&mut client, Role::Toggle, "FPS monitor");
    assert!(saved(&mut client).expect("settings saved").fps_monitor);

    let submitted = app_client::FrameRates {
        current: Some(118),
        low: Some(60),
        target: Some(120),
        cadence: Some(120),
        lag: None,
        presented: false,
    };
    client.set_frame_rates(submitted);
    assert!(monitor(&mut client).unwrap().has(StateBits::PASSES));
    let frame = client.frame(1);
    for label in ["118", "1 min low", "60", "120 target", "120 Hz link"] {
        let text = &frame.resolved[find(frame, Role::Text, label)];
        assert!(text.state.has(StateBits::PASSES));
    }
    let named = |frame: &kit_frame::frame::Frame, label: &str| {
        (frame.resolved.iter()).any(|element| frame.name(element.name) == label)
    };
    assert!(!named(frame, "Lag"), "no lag without presentations");

    // The lag shares the low's line, so the panel keeps its size, with or without the display
    // link's line (the installed app on macOS has none).
    for cadence in [Some(120), None] {
        let panel = |client: &mut Client, rates| {
            client.set_frame_rates(rates);
            let frame = client.frame(1);
            edges(frame, find(frame, Role::Region, "FPS monitor"))
        };
        let without = panel(
            &mut client,
            app_client::FrameRates {
                cadence,
                ..submitted
            },
        );
        let with = panel(
            &mut client,
            app_client::FrameRates {
                cadence,
                low: Some(120),
                lag: Some(125),
                presented: true,
                ..submitted
            },
        );
        assert_eq!(without, with, "cadence {cadence:?}");
        let frame = client.frame(1);
        let (left, _, right, _) = with;
        let low = edges(frame, find(frame, Role::Text, "120"));
        let lag = edges(frame, find(frame, Role::Text, "Lag"));
        let ms = edges(frame, find(frame, Role::Text, "125 ms"));
        assert!(low.0 >= left && ms.2 <= right, "inside the panel");
        assert!(low.2 < lag.0, "the low and the lag apart");
    }

    click(&mut client, Role::Button, "close");
    click(&mut client, Role::Button, "Return to Game");
    let frame = client.frame(1);
    let (left, _, _, _) = edges(frame, find(frame, Role::Region, "FPS monitor"));
    let (_, _, log_right, _) = edges(frame, find(frame, Role::Button, "Show log"));
    assert!(log_right < left);

    open_settings(&mut client);
    click(&mut client, Role::Toggle, "FPS monitor");
    assert!(!saved(&mut client).expect("settings saved").fps_monitor);
    assert!(monitor(&mut client).is_none());
}

#[test]
fn the_fps_monitor_names_the_tier_and_follows_a_drop() {
    use kit_ui::input::Tier;

    /// The tier words the FPS monitor's panel holds.
    fn shown(client: &mut Client) -> Vec<String> {
        let frame = client.frame(1);
        let (left, top, right, bottom) = edges(frame, find(frame, Role::Region, "FPS monitor"));
        frame
            .resolved
            .iter()
            .enumerate()
            .filter(|(_, element)| element.role == Role::Text)
            .filter(|(index, _)| {
                let (l, t, r, b) = edges(frame, *index);
                l >= left && r <= right && t >= top && b <= bottom
            })
            .map(|(_, element)| frame.name(element.name).to_owned())
            .filter(|name| name == "Enhanced" || name == "Baseline")
            .collect()
    }

    let mut client = in_game();
    open_settings(&mut client);
    click(&mut client, Role::Toggle, "FPS monitor");
    click(&mut client, Role::Button, "close");
    click(&mut client, Role::Button, "Return to Game");
    client.set_frame_rates(app_client::FrameRates {
        current: Some(118),
        low: Some(60),
        target: Some(120),
        cadence: Some(120),
        lag: Some(21),
        presented: true,
    });
    client.handle(Input::Device(DeviceInput::Tier(Tier::Enhanced)));
    assert_eq!(shown(&mut client), ["Enhanced"]);
    // The rate rule drops the tier during play.
    client.handle(Input::Device(DeviceInput::Tier(Tier::Baseline)));
    assert_eq!(shown(&mut client), ["Baseline"]);
}

#[test]
fn each_automatic_choice_is_sent_to_the_session_with_the_stops() {
    use app_client::command::SessionCommand;
    use app_client::settings::Setting;
    use vellum_protocol::StopsSetting;

    type Read = fn(&StopsSetting) -> bool;
    type Switch = (fn(bool) -> Setting, Read);
    let switches: [Switch; 3] = [
        (Setting::AutoTap, |stops| stops.auto_tap),
        (Setting::AutoOrder, |stops| stops.auto_order),
        (Setting::AutoReplacement, |stops| stops.auto_replacement),
    ];
    for (setting, read) in switches {
        let mut client = in_game();
        while client.next_command().is_some() {}
        for on in [false, true] {
            client.dispatch(&Action::new(SettingsMessage::Change(setting(on))));
            let sent: Vec<_> = std::iter::from_fn(|| client.next_command())
                .filter_map(|command| match command {
                    SessionCommand::SetStops(_, stops) => Some(stops),
                    _ => None,
                })
                .collect();
            assert_eq!(sent.len(), 1, "{:?}", setting(on));
            assert_eq!(read(&sent[0]), on, "{:?}", setting(on));
            assert_eq!(saved(&mut client).map(|s| read(&s.stops)), Some(on));
        }
    }
}

#[test]
fn a_key_that_changes_the_window_saves_the_new_mode() {
    use app_client::settings::WindowMode;
    let mut client = in_game();
    client.handle(Input::Device(DeviceInput::Fullscreen(false)));
    let settings = saved(&mut client).expect("a save");
    assert_eq!(settings.window_mode, WindowMode::Windowed);
    client.handle(Input::Device(DeviceInput::Fullscreen(true)));
    let settings = saved(&mut client).expect("a save");
    assert_eq!(settings.window_mode, WindowMode::Fullscreen);
    // A window already in the saved mode asks for no save.
    client.handle(Input::Device(DeviceInput::Fullscreen(true)));
    assert!(saved(&mut client).is_none());
}

#[test]
fn a_window_the_player_resized_is_saved_as_the_current_size() {
    use app_client::settings::WindowSize;
    let mut client = in_game();
    let resized = |width, height| Input::Device(DeviceInput::WindowSize { width, height });
    client.handle(resized(1333, 777));
    let settings = saved(&mut client).expect("a save");
    assert_eq!(settings.window_size, WindowSize::Custom(1333, 777));
    // The same size asks for no save, and a listed size is that choice, not a custom one.
    client.handle(resized(1333, 777));
    assert!(saved(&mut client).is_none());
    client.handle(resized(1600, 900));
    let settings = saved(&mut client).expect("a save");
    assert_eq!(settings.window_size, WindowSize::Hd900);
}

#[test]
fn choosing_font_scale_enlarges_the_card_s_rows_and_restores_from_saved_settings() {
    use app_client::settings::FontScale;

    let height = |client: &mut Client| {
        reveal(client, Role::Toggle, "Auto Tap");
        let frame = client.frame(1);
        let (_, top, _, bottom) = edges(frame, find(frame, Role::Toggle, "Auto Tap"));
        bottom - top
    };
    let choose = |client: &mut Client, value: &str| {
        click(client, Role::Button, "Font Scale");
        click(client, Role::MenuItem, value);
    };

    let mut live = in_game();
    open_settings(&mut live);
    let normal = height(&mut live);
    choose(&mut live, "150%");
    let large = height(&mut live);
    assert!(large > normal + 4.0, "{large} vs {normal}");
    let settings = saved(&mut live).expect("font scale was saved");
    assert_eq!(settings.font_scale, FontScale::Percent150);

    let mut restored = in_game();
    restored.handle(Input::Settings(settings));
    open_settings(&mut restored);
    assert!((height(&mut restored) - large).abs() < 0.01);

    choose(&mut live, "100%");
    assert!((height(&mut live) - normal).abs() < 0.01);
}

#[test]
fn the_back_button_closes_settings_as_escape_does() {
    let mut client = in_game();
    open_settings(&mut client);
    assert!(controls(&mut client).contains(&"Auto Tap".to_owned()));
    let mouse = |phase, button| {
        Input::Device(DeviceInput::Pointer(kit_ui::input::Pointer {
            id: 0,
            kind: kit_ui::input::PointerKind::Mouse,
            phase,
            position: glam::Vec2::new(10.0, 10.0),
            button,
            wheel: glam::Vec2::ZERO,
            modifiers: Modifiers::default(),
        }))
    };
    // Forward and a pinch reach the client and change nothing.
    client.handle(mouse(
        kit_ui::input::PointerPhase::Down,
        kit_ui::input::Button::Forward,
    ));
    client.handle(mouse(
        kit_ui::input::PointerPhase::Magnify,
        kit_ui::input::Button::None,
    ));
    assert!(controls(&mut client).contains(&"Auto Tap".to_owned()));
    client.handle(mouse(
        kit_ui::input::PointerPhase::Down,
        kit_ui::input::Button::Back,
    ));
    assert!(!controls(&mut client).contains(&"Auto Tap".to_owned()));
}
