//! The failure notice: `Input::Failure` shows one line at the top of the screen with the words
//! of its failure, `GameStopped` alone carries a `Resume` button that asks the session to resume
//! the game, a tap on it takes it away, and a refused command shows nothing.

use app_client::command::{Reply, SessionCommand};
use app_client::{Client, Config, Failure, Input, SaveFailure};
use glam::Vec2;
use kit_frame::frame::{Frame, Role};
use kit_ui::input::Input as DeviceInput;
use kit_ui::input::{Button, Insets, Modifiers, Pointer, PointerKind, PointerPhase, Size};
use vellum_protocol::{SessionError, SessionId};

const NOTICE: &str = "failure notice";

/// A client in a 1600 by 900 window, on the start screen.
fn client_on_start() -> Client {
    let mut client = Client::new(crate::test_data::data(), Config::LARGEST);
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

fn frame(client: &mut Client, now: u64) -> Frame {
    client.frame(now * 1_000_000_000).clone()
}

fn named<'a>(frame: &'a Frame, role: Role, name: &str) -> Option<&'a kit_frame::frame::Resolved> {
    (frame.resolved.iter()).find(|element| element.role == role && frame.name(element.name) == name)
}

fn reads(frame: &Frame, words: &str) -> bool {
    (frame.resolved.iter()).any(|element| frame.name(element.name) == words)
}

fn press(client: &mut Client, at: Vec2) {
    for phase in [PointerPhase::Down, PointerPhase::Up] {
        client.handle(Input::Device(DeviceInput::Pointer(Pointer {
            id: 0,
            kind: PointerKind::Mouse,
            phase,
            position: at,
            button: Button::Primary,
            wheel: Vec2::ZERO,
            modifiers: Modifiers::default(),
        })));
    }
}

fn middle(element: &kit_frame::frame::Resolved) -> Vec2 {
    element.corners.iter().copied().sum::<Vec2>() / 4.0
}

/// The `Resume` commands the client has queued. The start screen queues others of its own.
fn resumes(client: &mut Client) -> usize {
    std::iter::from_fn(|| client.next_command())
        .filter(|command| *command == SessionCommand::Resume)
        .count()
}

#[test]
fn each_failure_shows_its_words_and_only_a_stopped_game_offers_resume() {
    let words = [
        (Failure::GameStopped, "The game stopped.", true),
        (
            Failure::SaveNotRestored,
            "A saved game could not be restored.",
            false,
        ),
        (
            Failure::SaveFailed(SaveFailure::default()),
            "Could not save.",
            false,
        ),
        (Failure::SettingsReset, "Settings were reset.", false),
        (Failure::GameNotStarted, "The game could not start.", false),
    ];
    for (failure, text, resumes) in words {
        let mut client = client_on_start();
        assert!(named(&frame(&mut client, 1), Role::Region, NOTICE).is_none());
        client.handle(Input::Failure(failure));
        let shown = frame(&mut client, 2);
        assert!(
            named(&shown, Role::Region, NOTICE).is_some(),
            "{failure:?} shows the notice"
        );
        assert!(reads(&shown, text), "{failure:?} reads {text:?}");
        assert_eq!(
            named(&shown, Role::Button, "Resume").is_some(),
            resumes,
            "{failure:?} has a Resume button only when the game stopped"
        );
    }
}

#[test]
fn resume_asks_the_session_to_resume_and_dismisses_the_notice() {
    let mut client = client_on_start();
    client.handle(Input::Failure(Failure::GameStopped));
    let shown = frame(&mut client, 1);
    let resume = named(&shown, Role::Button, "Resume").expect("a Resume button");
    press(&mut client, middle(resume));
    assert_eq!(resumes(&mut client), 1);
    assert!(named(&frame(&mut client, 2), Role::Region, NOTICE).is_none());
}

#[test]
fn a_tap_on_the_panel_dismisses_it_without_resuming() {
    let mut client = client_on_start();
    client.handle(Input::Failure(Failure::GameStopped));
    let shown = frame(&mut client, 1);
    let dismiss = named(&shown, Role::Button, "Close").expect("the dismissible message");
    press(&mut client, middle(dismiss));
    assert_eq!(resumes(&mut client), 0);
    assert!(named(&frame(&mut client, 2), Role::Region, NOTICE).is_none());
}

#[test]
fn a_later_failure_replaces_the_notice() {
    let mut client = client_on_start();
    client.handle(Input::Failure(Failure::GameStopped));
    client.handle(Input::Failure(Failure::SaveFailed(SaveFailure {
        kind: "settings",
        disk_full: false,
    })));
    let shown = frame(&mut client, 1);
    assert!(reads(&shown, "Could not save settings."));
    assert!(!reads(&shown, "Check disk space."));
    assert!(!reads(&shown, "The game stopped."));
    assert!(named(&shown, Role::Button, "Resume").is_none());
}

#[test]
fn a_refused_command_shows_no_notice() {
    let mut client = client_on_start();
    client.handle(Input::Reply(Reply::Done(Err(SessionError::NotDeciding))));
    assert!(named(&frame(&mut client, 1), Role::Region, NOTICE).is_none());
}

#[test]
fn game_stopped_shows_the_notice_and_resume_queues_resume_once() {
    let mut client = client_on_start();
    client.handle(Input::GameStopped(SessionId(1)));
    let shown = frame(&mut client, 1);
    assert!(named(&shown, Role::Region, NOTICE).is_some());
    assert!(reads(&shown, "The game stopped."));
    let resume = named(&shown, Role::Button, "Resume").expect("a Resume button");
    press(&mut client, middle(resume));
    assert_eq!(resumes(&mut client), 1);
    assert!(named(&frame(&mut client, 2), Role::Region, NOTICE).is_none());
}

// A still frame cannot tell whether an incoming notice sent a command,
// moved keyboard focus or dismissed a persistent failure when it expired.
#[test]
fn the_card_keeps_its_selection_while_a_failure_takes_precedence_over_an_update() {
    use kit_ui::input::Nav;
    let mut page = super::amethyst::home();
    page.nav(Nav::Down);
    page.still();
    let selection = page.focused_name().to_owned();
    assert_ne!(selection, "Single Player");
    let menu = page.find("region \"menu\"").rect();
    page.give_input(Input::Version(411));
    assert!(!reads(page.frame(), "v411"));
    page.give_input(Input::Updating(true));
    page.still();
    let update = page.find("region \"update notice\"").rect();
    assert!(update.bottom() <= menu.bottom());
    assert_eq!(page.focused_name(), selection);
    page.give_input(Input::Failure(Failure::SaveNotRestored));
    page.still();
    page.find("text \"A saved game could not be restored.\"");
    assert!(!reads(page.frame(), "Updating"));
    assert_eq!(page.focused_name(), selection);
    page.press("button \"Close\"");
    page.still();
    assert!(reads(page.frame(), "Updating"));
    page.give_input(Input::Updating(false));
    page.give_input(Input::Updated(412));
    assert!(reads(page.frame(), "Updated to v412"));
    page.still();
    assert!(!reads(page.frame(), "Updated to v412"));
    assert!(!reads(page.frame(), "v412"));
    assert_eq!(page.find("region \"menu\"").rect(), menu);
    assert_eq!(resumes(page.client_mut()), 0);
}

// The resolved tree includes the spinner even when its artwork is absent.
// Only the game has a separate Enhanced pass for the opponent's spinner.
#[test]
fn the_menu_paints_the_update_spinner_in_both_tiers() {
    use kit_ui::input::Tier;
    for tier in [Tier::Baseline, Tier::Enhanced] {
        let mut page = super::amethyst::home().with_tier(tier);
        page.set_looking(true);
        page.give_input(Input::Updating(true));
        page.still();
        let frame = page.frame();
        let owner = frame
            .resolved
            .iter()
            .position(|item| frame.name(item.name) == "update spinner")
            .expect("the update spinner");
        assert!(
            frame.draws.iter().zip(&frame.owners).any(|(draw, index)| {
                usize::try_from(*index) == Ok(owner)
                    && draw.tint == kit_base::tokens::color::AMETHYST_HEADING
            }),
            "{tier:?}"
        );
    }
}

// Traversing groups and then moving within the row must reach both actions
// even when the menu body scrolls independently of the notice.
#[test]
fn a_controller_can_choose_between_dismissing_and_resuming() {
    use kit_ui::input::Nav;
    let mut page = super::amethyst::home();
    page.give_input(Input::Failure(Failure::GameStopped));
    page.still();
    page.nav(Nav::NextGroup);
    assert_eq!(page.focused_name(), "Close");
    page.nav(Nav::Right);
    assert_eq!(page.focused_name(), "Resume");
    page.nav(Nav::Left);
    page.nav(Nav::Confirm);
    page.still();
    assert!(!reads(page.frame(), "The game stopped."));
    assert_eq!(resumes(page.client_mut()), 0);
}

#[test]
fn repeated_panic_notice_offers_console_with_rewind_suggestion() {
    let mut client = client_on_start();
    client.handle(Input::Failure(Failure::RepeatedPanic));
    let shown = frame(&mut client, 1);
    let console = named(&shown, Role::Button, "Console").expect("a Console button");
    press(&mut client, middle(console));
    let _ = frame(&mut client, 2);
    assert!(client.console_open(), "pressing Console opens the console");
    assert_eq!(
        client.console_ghost().as_deref(),
        Some("rewind decision 1 --reroll"),
        "repeated panic prefills the rewind suggestion"
    );
}

#[test]
fn console_hint_shows_platform_wording_and_opens_console() {
    let mut regular = client_on_start();
    regular.handle(Input::Failure(Failure::SoftLocked));
    let shown = frame(&mut regular, 1);
    assert!(
        reads(
            &shown,
            "Something went wrong. Press ` for the debug console."
        ),
        "keyboard hint wording"
    );
    let console = named(&shown, Role::Button, "Console").expect("a Console button");
    press(&mut regular, middle(console));
    let _ = frame(&mut regular, 2);
    assert!(regular.console_open());
    assert_eq!(regular.console_ghost().as_deref(), Some("decision"));

    let mut compact = Client::new(crate::test_data::data(), Config::LARGEST);
    compact.handle(Input::Device(DeviceInput::Surface {
        size: Size {
            width: 393.0,
            height: 759.0,
        },
        scale: 2.0,
        safe_area: Insets::default(),
    }));
    compact.handle(Input::Agents(Vec::new()));
    compact.handle(Input::Failure(Failure::SoftLocked));
    let compact_frame = frame(&mut compact, 1);
    assert!(
        reads(&compact_frame, "Hold three fingers for the debug console."),
        "gesture hint wording"
    );
}

#[test]
fn a_full_disk_adds_the_advice_to_check_disk_space() {
    let mut client = client_on_start();
    client.handle(Input::Failure(Failure::SaveFailed(SaveFailure {
        kind: "ledger",
        disk_full: true,
    })));
    assert!(reads(
        &frame(&mut client, 1),
        "Could not save the game history. Check disk space."
    ));
}

#[test]
fn the_main_menu_never_scrolls_at_default_text_scale_with_an_update_notice() {
    use app_screens::screens::start::Continuable;

    let sizes = [
        ("reported desktop", 1728.0, 1117.0),
        ("desktop", 1600.0, 900.0),
        ("phone", 393.0, 780.0),
    ];
    for (label, width, height) in sizes {
        for with_continue in [false, true] {
            for notice in [None, Some(29), Some(0)] {
                let mut page = super::amethyst::home_at(Size { width, height });
                if with_continue {
                    page.give_input(Input::SavedGame(Continuable::Solo));
                }
                match notice {
                    Some(0) => {
                        page.give_input(Input::Updating(true));
                        page.still();
                    }
                    Some(serial) => {
                        page.give_input(Input::Updated(serial));
                    }
                    None => page.still(),
                }
                let frame = page.frame();
                let scroll_height = frame
                    .resolved
                    .iter()
                    .find(|item| frame.name(item.name) == "card scroll")
                    .map_or(0.0, |item| {
                        let min_y = item
                            .corners
                            .iter()
                            .map(|c| c.y)
                            .fold(f32::INFINITY, f32::min);
                        let max_y = item
                            .corners
                            .iter()
                            .map(|c| c.y)
                            .fold(f32::NEG_INFINITY, f32::max);
                        max_y - min_y
                    });
                assert!(
                    scroll_height == 0.0,
                    "{label} (continue={with_continue}, notice={notice:?}): main menu scrolled (thumb height {scroll_height})",
                );
                if with_continue {
                    assert!(reads(frame, "Continue"), "{label}: missing Continue");
                }
                if notice == Some(29) {
                    assert!(
                        reads(frame, "Updated to v29"),
                        "{label}: missing Updated to v29"
                    );
                }
                if notice == Some(0) {
                    assert!(
                        reads(frame, "update notice"),
                        "{label}: missing update notice"
                    );
                }
            }
        }
    }
}
