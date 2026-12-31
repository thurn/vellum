//! The client's idle and safe-swap accessors (`Client::screen`, `Client::sheet_open`,
//! `Client::game_in_progress`) across the start and game screens.

use app_client::{Client, Config, Input, Screen};
use kit_ui::input::Input as DeviceInput;
use kit_ui::input::{Insets, Key, KeyCode, KeyPhase, Modifiers, Size};
use vellum_protocol::GameUpdate;
use vellum_protocol::protocol::{LossReason, OutcomeView, Side, Status};
use vellum_protocol::testing::{ScriptBuilder, ViewBuilder};

/// A client on macOS in a 1600 by 900 window, initialized on the start screen.
fn client_on_start() -> Client {
    let mut client = Client::new(
        crate::test_data::data(),
        Config {
            elements: 2048,
            draws: 2048,
            name_bytes: 65_536,
            native_text_entry: false,
        },
    );
    client.handle(Input::Device(DeviceInput::Platform {
        mac: true,
        handheld: false,
    }));
    client.handle(Input::Device(DeviceInput::Surface {
        size: Size {
            width: 1600.0,
            height: 900.0,
        },
        scale: 2.0,
        safe_area: Insets::default(),
    }));
    client.handle(Input::Agents(Vec::new()));
    client
}

fn game_view(status: Status) -> GameUpdate {
    let mut builder = ViewBuilder::sample();
    builder.script(ScriptBuilder::reset().build());
    let mut view = builder.build();
    view.status = status;
    GameUpdate {
        session: vellum_protocol::SessionId(1),
        view,
    }
}

fn key(client: &mut Client, code: KeyCode, command: bool) {
    for phase in [KeyPhase::Down, KeyPhase::Up] {
        client.handle(Input::Device(DeviceInput::Key(Key {
            code,
            phase,
            modifiers: Modifiers {
                command,
                ..Modifiers::default()
            },
        })));
    }
}

#[test]
fn accessors_report_start_screen_and_sheets() {
    let mut client = client_on_start();
    client.frame(0);
    assert_eq!(client.screen(), Screen::Start);
    assert!(!client.sheet_open());
    assert!(!client.game_in_progress());

    // Opening the bug report sheet sets `sheet_open` without leaving the start screen.
    key(&mut client, KeyCode::B, true);
    client.frame(1_000_000);
    assert_eq!(client.screen(), Screen::Start);
    assert!(client.sheet_open());

    // Escape closes the sheet again.
    key(&mut client, KeyCode::Escape, false);
    client.frame(2_000_000);
    assert_eq!(client.screen(), Screen::Start);
    assert!(!client.sheet_open());
}

#[test]
fn accessors_report_game_in_progress_and_game_over() {
    let mut client = client_on_start();
    client.handle(Input::Update(Box::new(game_view(Status::Playing))));
    client.frame(0);
    assert_eq!(client.screen(), Screen::Game);
    assert!(!client.sheet_open());
    assert!(client.game_in_progress());

    client.handle(Input::Update(Box::new(game_view(Status::Over {
        outcome: OutcomeView::Win {
            winner: Side::YOU,
            reason: LossReason::Life,
            by: None,
            with: Vec::new(),
        },
    }))));
    client.frame(1_000_000);
    assert_eq!(client.screen(), Screen::Game);
    assert!(!client.game_in_progress());
}

#[test]
fn menu_dust_uses_display_ticks_and_freezes_across_suspension() {
    use app_client::driver::Duration;
    use kit_frame::frame::{Frame, Material, Wake};
    use kit_ui::input::{Lifecycle, Tier};

    // Each mote is three consecutive round panels: a halo four times the
    // dot's size, a halo twice its size, then the dot. Find the dots by that
    // shape, because other panels on the page can be as small as a dot.
    let dust = |frame: &Frame| {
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
                (trio[1].params[0] - 2.0 * dot).abs() < 1e-3
                    && (trio[0].params[0] - 4.0 * dot).abs() < 1e-3
            })
            .map(|trio| trio[2])
            .collect::<Vec<_>>()
    };
    for tier in [Tier::Baseline, Tier::Enhanced] {
        let mut page = super::amethyst::home();
        page.give_input(Input::Device(DeviceInput::Tier(tier)));
        page.still();
        assert_eq!(page.client_mut().wake(), Wake::Never);
        assert_eq!(page.client_mut().display_wake(), Wake::Now);
        let first = dust(page.frame());
        let expected = if tier == Tier::Enhanced {
            // The home page draws 22 motes in Enhanced and skips those near a control or a
            // line of text. The Amethyst buttons are larger, so about a third survive.
            5..=80
        } else {
            1..=8
        };
        assert!(
            expected.contains(&first.len()),
            "found {} motes in {tier:?}",
            first.len()
        );
        page.step(Duration::from_millis(4_000));
        let later = dust(page.frame());
        assert_ne!(first, later);
        let mut other = super::amethyst::home();
        other.give_input(Input::Device(DeviceInput::Tier(tier)));
        other.still();
        for _ in 0..40 {
            other.step(Duration::from_millis(100));
        }
        assert_eq!(later, dust(other.frame()));
        page.give_input(Input::Device(DeviceInput::Lifecycle(Lifecycle::Suspended)));
        page.still();
        assert_eq!(page.client_mut().display_wake(), Wake::Never);
        assert!(page.frame().menu_light.is_none() && dust(page.frame()).is_empty());
        page.step(Duration::from_millis(60_000));
        page.give_input(Input::Device(DeviceInput::Lifecycle(Lifecycle::Resumed)));
        assert_eq!(later, dust(page.frame()));
        page.give_input(Input::Update(Box::new(game_view(Status::Playing))));
        // The menu's card is gone. Only the HUD buttons over the table may stay lit, as bare
        // faces, and only in Enhanced.
        assert!(
            page.frame()
                .menu_faces
                .iter()
                .all(|face| face.bare && tier == Tier::Enhanced)
        );
        assert!(page.frame().menu_light.is_none());
    }
}

// A swap while Confirm is down loses its release. A swap inside an editor
// loses the selection, even though the string itself can be restored.
#[test]
fn only_an_unoccupied_menu_can_swap_while_the_particles_move() {
    use kit_ui::input::{KeyCode, PadButton, PadEvent};
    let mut page = super::amethyst::home();
    assert!(page.client_mut().ready_for_swap());
    page.pad(PadEvent::Down(PadButton::South));
    assert!(!page.client_mut().ready_for_swap());
    page.pad(PadEvent::Up(PadButton::South));
    page.still();
    assert!(page.client_mut().ready_for_swap());
    page.press("button \"Constructed\"");
    page.still();
    assert!(page.client_mut().ready_for_swap());
    page.press("button \"YOUR DECK\"");
    page.still();
    assert!(!page.client_mut().ready_for_swap());
    page.key(KeyCode::Escape);
    page.still();
    assert!(page.client_mut().ready_for_swap());
}

// The installed session announces a resumed game before its first board.
// The agent list can arrive in the gap and the host can draw that frame.
#[test]
fn an_announced_resume_never_shows_home_while_waiting_for_the_board() {
    let mut client = Client::new(crate::test_data::data(), Config::LARGEST);
    client.handle(Input::GameStarted {
        session: vellum_protocol::SessionId(1),
        game: None,
        resumed: true,
    });
    client.handle(Input::Agents(Vec::new()));
    client.apply_handoff(&serde_json::json!({"screen":"start","menu":{"route":"single-player"}}));
    assert_eq!(client.screen(), Screen::Game);
    assert!(!client.ready_for_swap());
    let frame = client.frame(0);
    assert!(frame.menu_faces.is_empty());
    assert!(
        !frame
            .resolved
            .iter()
            .any(|node| frame.name(node.name) == "start")
    );
    client.handle(Input::Update(Box::new(game_view(Status::Playing))));
    assert!(client.frame(1).menu_faces.is_empty());
    assert!(client.game_in_progress());
}

// The GPU tier can change between presses. Compare actual target positions
// and the surfaces handed to the renderer, including the scrolled-out rows
// which are still needed by the inspector and focus navigation.
#[test]
fn the_settings_viewport_limits_paint_and_preserves_targets_across_tiers() {
    use kit_ui::input::{Nav, Tier};

    let mut page = super::amethyst::home();
    page.press("button \"Settings\"");
    page.still();
    page.key(KeyCode::Tab);
    page.nav_to(Nav::Down, "Resolution");
    page.still();
    page.nav(Nav::Confirm);
    page.still();
    page.find("menuitem \"1360 x 765\"");
    let mut previous = None;
    for tier in [Tier::Baseline, Tier::Enhanced] {
        page.give_input(Input::Device(DeviceInput::Tier(tier)));
        page.still();
        let frame = page.frame();
        let targets = frame
            .resolved
            .iter()
            .filter(|item| item.interactive)
            .map(|item| (item.id, item.corners, item.clip))
            .collect::<Vec<_>>();
        assert!(!targets.is_empty());
        if let Some(expected) = previous.replace(targets.clone()) {
            assert_eq!(targets, expected);
        }
        let mut outside = 0;
        for item in &frame.resolved {
            let Some(clip) = item.clip else { continue };
            if item.corners.iter().all(|p| p.y <= clip.y)
                || item.corners.iter().all(|p| p.y >= clip.bottom())
            {
                outside += 1;
                assert!(
                    !frame.menu_faces.iter().any(|face| face.id == item.id),
                    "a fully clipped {} still has a surface",
                    frame.name(item.name)
                );
            }
        }
        assert!(outside > 0, "the list must extend past the viewport");
    }
}

#[test]
fn a_baseline_table_with_hud_buttons_at_rest_requests_no_frames() {
    use kit_frame::frame::Wake;
    use kit_ui::input::Tier;

    let mut client = super::table_surfaces::paying(Tier::Baseline);
    for at in [2_000, 2_500, 3_000] {
        let frame = client.frame(at * 1_000_000);
        assert!(frame.menu_faces.is_empty() && frame.menu_light.is_none());
        assert!(!frame.ambient_motion);
    }
    assert_eq!(client.display_wake(), Wake::Never);
}
