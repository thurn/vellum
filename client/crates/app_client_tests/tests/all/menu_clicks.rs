//! Mouse clicks on the out-of-game menu's buttons, given as a macOS host gave them to a player
//! who found that clicking Constructed on the Single Player menu sometimes did nothing.
//!
//! The host reads the cursor's live position while a button is held. When the player released
//! and moved on at once, that read could reach the client before the release, which still
//! carried the press's position: the pointer seemed to leave the button and come back, and the
//! menu dropped the press. A frame check sees only one resolved frame, so these drive the press,
//! the moves and the release one at a time.

use app_client::Input;
use app_client::command::{Request, SessionCommand};
use app_client::driver::{Duration, OPEN, Page, Recording};
use app_client::settings::{RenderScale, Settings};
use glam::Vec2;
use kit_ui::input::{Button, Input as Device, Modifiers, Pointer, PointerKind, PointerPhase, Size};
use vellum_messages::Msg;
use vellum_protocol::ipc::{FixtureMessage, LIST_AGENTS, START_GAME};
use vellum_protocol::protocol::Side;
use vellum_protocol::{
    AgentView, COMMANDER_FORMAT, MatchLength, MatchOptions, RANDOM_DECK, StartRequest,
};

const CONSTRUCTED: &str = "button \"Constructed\"";
const SINGLE_PLAYER: &str = "button \"Single Player\"";

/// The main menu in the report's window, 1728 by 1117 points at scale 2.
fn home() -> Page {
    let messages = vec![
        FixtureMessage::response(
            LIST_AGENTS,
            &vec![AgentView {
                name: "random".to_owned(),
                title: Msg::literal("Random"),
                description: Msg::literal("Random player"),
            }],
        ),
        FixtureMessage::Event {
            event: OPEN.to_owned(),
            payload: "start".into(),
        },
        FixtureMessage::response(START_GAME, &()),
        FixtureMessage::response("open_room", &()),
    ];
    let mut page = Page::new(
        crate::test_data::data(),
        Recording(messages).into(),
        Side::YOU,
        Size {
            width: 1728.0,
            height: 1117.0,
        },
    )
    .unwrap()
    .with_scale(2.0);
    page.still();
    page
}

fn single_player() -> Page {
    let mut page = home();
    page.press(SINGLE_PLAYER);
    page.still();
    page
}

fn center(page: &mut Page, locator: &str) -> (f32, f32) {
    let rect = page.find(locator).rect;
    (rect.x + rect.width / 2.0, rect.y + rect.height / 2.0)
}

fn mouse(page: &mut Page, phase: PointerPhase, (x, y): (f32, f32)) {
    let button = if phase == PointerPhase::Move {
        Button::None
    } else {
        Button::Primary
    };
    page.give_input(Input::Device(Device::Pointer(Pointer {
        id: 0,
        kind: PointerKind::Mouse,
        phase,
        position: Vec2::new(x, y),
        button,
        wheel: Vec2::ZERO,
        modifiers: Modifiers::default(),
    })));
}

/// One click as the report's frame log holds it: the press, the moves the host gave while it
/// was held, each to the cursor's live position, and the release at the press's own position.
fn click(page: &mut Page, at: (f32, f32), held_ms: u64, moves: &[(f32, f32)]) {
    mouse(page, PointerPhase::Move, at);
    mouse(page, PointerPhase::Down, at);
    page.step(Duration::from_millis(held_ms));
    for &to in moves {
        mouse(page, PointerPhase::Move, to);
    }
    mouse(page, PointerPhase::Up, at);
    page.still();
}

#[test]
fn a_click_on_constructed_opens_it_when_the_pointer_has_moved_on() {
    // The host reported a move onto another format before delivering the release
    // at the original press position. Find both targets in the current layout.
    let mut page = single_player();
    let at = center(&mut page, CONSTRUCTED);
    let moved = center(&mut page, "button \"Dandân\"");
    click(&mut page, at, 992, &[moved]);
    page.find("text \"Constructed\"");
}

#[test]
fn a_click_on_close_goes_back_when_the_pointer_has_moved_on() {
    // The report's two clicks on the Constructed screen's close button that did nothing,
    // moved so that each press lands on the middle of the button, which this build places a
    // little higher than the report's did.
    for (from, held, moves) in [
        ((1125.0, 200.8), 8, vec![(1074.0, 322.4), (1058.3, 361.1)]),
        ((1118.7, 202.6), 225, vec![(1093.4, 272.4)]),
    ] {
        let mut page = single_player();
        page.press(CONSTRUCTED);
        page.still();
        assert!(page.try_find(CONSTRUCTED).is_err());
        let at = center(&mut page, "button \"close\"");
        let shift = |(x, y): (f32, f32)| (x - from.0 + at.0, y - from.1 + at.1);
        let moves: Vec<_> = moves.into_iter().map(shift).collect();
        click(&mut page, at, held, &moves);
        page.find(CONSTRUCTED);
    }
}

/// A click while the menu still moves after a page change, a release in the same frame as its
/// press included, opens the page every time.
#[test]
fn a_click_during_the_page_change_opens_constructed() {
    let at = center(&mut single_player(), CONSTRUCTED);
    for after in (0..400).step_by(40) {
        for held in [0, 80] {
            let mut page = home();
            page.press(SINGLE_PLAYER);
            page.step(Duration::from_millis(after));
            click(&mut page, at, held, &[]);
            assert!(
                page.try_find(CONSTRUCTED).is_err(),
                "a click {after} ms into the page change, held {held} ms, did nothing"
            );
        }
    }
}

/// A mouse press that leaves its button and is released elsewhere still does nothing.
#[test]
fn a_press_released_off_its_button_does_nothing() {
    let mut page = single_player();
    let at = center(&mut page, CONSTRUCTED);
    mouse(&mut page, PointerPhase::Move, at);
    mouse(&mut page, PointerPhase::Down, at);
    mouse(&mut page, PointerPhase::Move, (40.0, 40.0));
    mouse(&mut page, PointerPhase::Up, (40.0, 40.0));
    page.still();
    page.find(CONSTRUCTED);
}

/// The settings page in the report's window, and a mouse click at `at`.
fn settings() -> Page {
    let mut page = home();
    page.press("button \"Settings\"");
    page.still();
    page
}

fn tap(page: &mut Page, at: (f32, f32)) {
    click(page, at, 100, &[]);
}

fn saved(page: &mut Page) -> Option<Settings> {
    std::iter::from_fn(|| page.client_mut().next_request())
        .filter_map(|request| match request {
            Request::SaveSettings(settings) => Some(settings),
            _ => None,
        })
        .last()
}

/// Opens the Resolution list with a click and clicks the choice named `label`.
fn choose(page: &mut Page, label: &str) {
    let field = center(page, "button \"Resolution\"");
    tap(page, field);
    let at = center(page, &format!("menuitem \"{label}\""));
    tap(page, at);
}

/// The report's player had chosen a lower render scale and clicked the first choice to go
/// back. The click did nothing.
#[test]
fn clicking_the_first_resolution_choice_selects_it() {
    let mut page = settings();
    choose(&mut page, "2419 x 1564");
    assert_eq!(
        saved(&mut page).unwrap().render_scale,
        RenderScale::Percent70
    );
    choose(&mut page, "3456 x 2234");
    assert!(page.try_find("menuitem \"3456 x 2234\"").is_err());
    assert_eq!(saved(&mut page).unwrap().render_scale, RenderScale::Full);
}

/// A click on a choice while the list is still sliding out of its field selects it.
#[test]
fn clicking_a_resolution_choice_while_the_list_opens_selects_it() {
    for after in (0..600).step_by(30) {
        let mut page = settings();
        let field = center(&mut page, "button \"Resolution\"");
        mouse(&mut page, PointerPhase::Move, field);
        mouse(&mut page, PointerPhase::Down, field);
        page.step(Duration::from_millis(60));
        mouse(&mut page, PointerPhase::Up, field);
        page.step(Duration::from_millis(after));
        let at = center(&mut page, "menuitem \"2419 x 1564\"");
        click(&mut page, at, 100, &[]);
        assert_eq!(
            saved(&mut page).map(|settings| settings.render_scale),
            Some(RenderScale::Percent70),
            "a click {after} ms after the list opened did nothing"
        );
    }
}

const BEST_OF_ONE: &str = "button \"Best of 1\"";
const BEST_OF_THREE: &str = "button \"Best of 3\"";
const ANTE: &str = "toggle \"Ante\"";

fn start_game(page: &mut Page) -> StartRequest {
    page.press("button \"Start\"");
    page.take_commands()
        .into_iter()
        .find_map(|command| match command {
            SessionCommand::Start(request) => Some(request),
            _ => None,
        })
        .expect("Start sends the selected solo setup")
}

#[test]
fn best_of_three_solo_setup_survives_back_and_handoff() {
    let mut page = single_player();
    page.press(CONSTRUCTED);
    page.still();
    page.find("text \"Cards won or lost to ante change decks only for this match.\"");
    page.press(BEST_OF_THREE);
    page.press(ANTE);
    page.press("button \"close\"");
    page.still();
    page.press(CONSTRUCTED);
    page.still();
    let saved = page.client_mut().handoff();

    let mut restored = home();
    restored.client_mut().apply_handoff(&saved);
    restored.still();
    let start = start_game(&mut restored);
    assert_eq!(start.match_length, MatchLength::BestOfThree);
    assert!(start.ante);
    assert!(start.fair);
    assert_eq!(start.deck, RANDOM_DECK);
    assert_eq!(start.opponent_deck.as_deref(), Some(RANDOM_DECK));

    page.press(BEST_OF_ONE);
    page.press("toggle \"Fair deal\"");
    let start = start_game(&mut page);
    assert_eq!(start.match_length, MatchLength::One);
    assert!(start.ante);
    assert!(!start.fair);
}

#[test]
fn best_of_three_solo_setup_restores_saved_defaults() {
    let mut page = single_player();
    page.press(CONSTRUCTED);
    page.still();
    let default_setup = page.client_mut().handoff();
    page.press(BEST_OF_THREE);
    page.press(ANTE);

    page.client_mut().apply_handoff(&default_setup);
    page.still();
    let start = start_game(&mut page);
    assert_eq!(start.match_length, MatchLength::One);
    assert!(!start.ante);
}

#[test]
fn best_of_three_solo_setup_stays_in_constructed() {
    for (label, format) in [("Dandân", "dandan"), ("Commander", COMMANDER_FORMAT)] {
        let mut page = single_player();
        page.press(CONSTRUCTED);
        page.still();
        page.press(BEST_OF_THREE);
        page.press(ANTE);
        page.press("button \"close\"");
        page.still();
        page.press(&format!("button \"{label}\""));
        page.still();
        assert!(page.try_find(BEST_OF_THREE).is_err());
        assert!(page.try_find(ANTE).is_err());
        let start = start_game(&mut page);
        assert_eq!(start.mode, Some(crate::screens::selected(format)));
        assert_eq!(start.match_length, MatchLength::One);
        assert!(!start.ante);
        assert!(start.fair);
    }
}

#[test]
fn best_of_three_host_setup_sends_options_only_for_constructed() {
    for (label, mode, deck, seats, options) in [
        (
            "Constructed",
            "constructed",
            RANDOM_DECK,
            2,
            MatchOptions {
                match_length: MatchLength::BestOfThree,
                ante: true,
            },
        ),
        (
            "Dandân",
            "dandan",
            "forgetful-fish",
            2,
            MatchOptions::default(),
        ),
        (
            "Commander",
            "commander",
            "commander-adeline",
            4,
            MatchOptions::default(),
        ),
    ] {
        let mut page = home();
        page.press("button \"Multiplayer\"");
        page.still();
        page.press("button \"Host game\"");
        page.still();
        page.press(BEST_OF_THREE);
        page.press(ANTE);
        let saved = page.client_mut().handoff();
        let mut restored = home();
        restored.client_mut().apply_handoff(&saved);
        restored.still();
        restored.press(&format!("button \"{label}\""));
        let commands = restored.take_commands();
        let open = commands
            .iter()
            .find_map(|command| match command {
                SessionCommand::OpenRoom(room) => Some(room),
                _ => None,
            })
            .expect("the chosen format opens a room");
        assert_eq!(open.options, options);
        assert_eq!(open.format.as_deref(), Some(mode));
        assert_eq!(open.deck, deck);
        assert_eq!(open.seats, seats);
    }
}

#[test]
fn best_of_three_guest_stories_show_fixed_options_before_ready() {
    for suffix in ["", "-phone"] {
        let mut page = crate::focus_look::story_with_replies(
            &format!("story/app_screens/multiplayer-room-guest-best-of-three{suffix}"),
            app_client::settings::FontScale::default(),
            [FixtureMessage::response("ready", &())],
        );
        let length = page.find("text \"Best of 3\"");
        let ante = page.find("text \"Ante on\"");
        let ready = page.find("toggle \"Ready\"");
        assert!(length.rect.y < ready.rect.y && ante.rect.y < ready.rect.y);
        assert!(page.try_find(BEST_OF_THREE).is_err());
        assert!(page.try_find(ANTE).is_err());
        page.take_commands();
        page.press("toggle \"Ready\"");
        assert_eq!(page.take_commands(), [SessionCommand::Ready(true)]);
    }
}

#[test]
fn commander_story_menus_send_the_selected_deck_key() {
    let story = |name, command| {
        crate::focus_look::story_with_replies(
            name,
            app_client::settings::FontScale::default(),
            [FixtureMessage::response(command, &())],
        )
    };
    let mut solo = story("story/app_screens/amethyst-solo-commander", START_GAME);
    let mut room = story("story/app_screens/multiplayer-room-host", "pick_deck");
    for page in [&mut solo, &mut room] {
        page.press("button \"YOUR DECK\"");
        page.still();
        for name in ["Random", "Dimir Hogaak", "Dandân"] {
            assert!(page.try_find(&format!("menuitem \"{name}\"")).is_err());
        }
        page.press("menuitem \"Urza\"");
        page.still();
    }
    let start = start_game(&mut solo);
    assert_eq!(start.mode, Some(crate::screens::selected("commander")));
    assert_eq!(start.deck, "commander-urza");
    assert_eq!(start.opponents, Some(3));
    assert_eq!(start.opponent_deck, None);
    assert!(
        room.take_commands()
            .contains(&SessionCommand::PickDeck("commander-urza".into()))
    );
}
