//! The room's card and the session commands and platform requests its presses send. A frame
//! check cannot observe a command or a copied link.

mod invite;
mod starting;
mod supplements;

use super::page;
use app_client::command::{Request, SessionCommand};
use app_client::driver::{OPEN, Page};
use app_client::{Failure, Input};
use kit_base::geometry::Window;
use kit_base::tokens::color;
use kit_frame::frame::{Material, StateBits};
use kit_ui::input::Input as DeviceInput;
use kit_ui::input::{Insets, KeyCode, Size};
use vellum_protocol::ipc::{FixtureMessage, LIST_AGENTS};
use vellum_protocol::multiplayer::{LobbyOffer, RoomState, RoomView, SeatPlayer, SeatView};

pub(super) const INVITE: &str =
    "https://playvellum.com/j#AQBkZWFkYmVlZmRlYWRiZWVmZGVhZGJlZWZkZWFkYmVlZg";

pub(super) fn seat(player: SeatPlayer, deck: Option<&str>, ready: bool) -> SeatView {
    SeatView {
        player,
        deck: deck.map(str::to_owned),
        ready,
        connected: true,
        attractions: 0,
        sticker_sheets: 0,
    }
}

/// A constructed room of three seats, Sam hosting with Alex ready and one open seat, as the
/// player in seat `you` sees it.
pub(super) fn room(you: u8, alex_ready: bool) -> RoomView {
    RoomView {
        mode: None,
        options: vellum_protocol::MatchOptions::default(),
        format: "constructed".to_owned(),
        invite: INVITE.to_owned(),
        seats: vec![
            seat(
                SeatPlayer::Host { name: "Sam".into() },
                Some("legacy-lands"),
                false,
            ),
            seat(
                SeatPlayer::Guest {
                    name: "Alex".into(),
                },
                alex_ready.then_some("legacy-doomsday"),
                alex_ready,
            ),
            seat(SeatPlayer::Open, None, false),
        ],
        you,
        state: RoomState::Gathering,
        supplement: None,
    }
}

/// The main menu, then the room `room` arriving.
pub(super) fn in_room(room: RoomView) -> Page {
    let mut page = page(
        vec![
            FixtureMessage::response(LIST_AGENTS, &super::agents()),
            FixtureMessage::Event {
                event: OPEN.to_owned(),
                payload: "start".into(),
            },
        ]
        .into_iter()
        // The session's answers to the room's commands, by the names a recording gives them.
        .chain(
            [
                "add_seat",
                "start_room",
                "pick_deck",
                "pick_supplement",
                "ready",
                "rename",
                "leave_room",
            ]
            .map(|command| FixtureMessage::response(command, &())),
        )
        .collect(),
    );
    page.give_input(Input::Room(room));
    page.still();
    page.take_commands();
    page
}

fn requests(page: &mut Page) -> Vec<Request> {
    std::iter::from_fn(|| page.next_request()).collect()
}

fn multiplayer() -> Page {
    let mut page = page(vec![
        FixtureMessage::response(LIST_AGENTS, &super::agents()),
        FixtureMessage::Event {
            event: OPEN.to_owned(),
            payload: "start".into(),
        },
        FixtureMessage::response("join", &()),
        FixtureMessage::response("cancel_join", &()),
        FixtureMessage::response("leave_room", &()),
        FixtureMessage::response("open_room", &()),
        FixtureMessage::response("resume_room", &()),
    ]);
    page.press("button \"Multiplayer\"");
    page.still();
    assert_eq!(
        page.take_commands(),
        vec![SessionCommand::WatchLobbies(true)]
    );
    page
}

#[test]
fn pasting_an_invite_enables_join_and_sends_the_link_to_the_host() {
    let mut page = multiplayer();
    assert!(page.try_find("button \"Paste\"").is_err());
    assert!(
        page.find("button \"Join game\"")
            .states()
            .has(StateBits::DISABLED)
    );
    page.press("field \"invite\"");
    requests(&mut page);
    page.chord("Cmd+V");
    assert_eq!(requests(&mut page), vec![Request::Paste]);
    page.give_input(Input::Device(DeviceInput::Paste(INVITE.to_owned())));
    page.still();
    assert_eq!(page.field("invite").text, INVITE);
    page.press("button \"Join game\"");
    page.still();
    assert_eq!(
        page.take_commands(),
        vec![
            SessionCommand::WatchLobbies(false),
            SessionCommand::Join {
                invite: INVITE.into(),
                name: String::new(),
            },
        ]
    );
}

#[test]
fn discovery_follows_the_multiplayer_page_and_stops_for_host_setup() {
    let mut page = multiplayer();
    assert!(page.try_find("text \"Open games\"").is_err());
    page.press("button \"Host game\"");
    page.still();
    assert_eq!(
        page.take_commands(),
        vec![SessionCommand::WatchLobbies(false)]
    );

    page.press("button \"close\"");
    page.still();
    assert_eq!(
        page.take_commands(),
        vec![SessionCommand::WatchLobbies(true)]
    );
    page.press("button \"close\"");
    page.still();
    assert_eq!(
        page.take_commands(),
        vec![SessionCommand::WatchLobbies(false)]
    );
}

#[test]
fn discovery_updates_the_open_page_and_join_uses_the_selected_lobby() {
    let mut page = multiplayer();
    let invite = "commander-invite";
    let unavailable = LobbyOffer {
        invite: "unsupported-invite".into(),
        host: "Lee".into(),
        format: "unsupported".into(),
        open_seats: 1,
        seats: 2,
    };
    page.give_input(Input::Lobbies(vec![unavailable.clone()]));
    assert!(page.try_find("text \"Open games\"").is_err());
    let offers = vec![
        unavailable,
        LobbyOffer {
            invite: "dandan-invite".into(),
            host: "Sam".into(),
            format: "dandan".into(),
            open_seats: 1,
            seats: 2,
        },
        LobbyOffer {
            invite: invite.into(),
            host: "Alex".into(),
            format: "commander".into(),
            open_seats: 2,
            seats: 4,
        },
    ];
    page.give_input(Input::Lobbies(offers.clone()));
    page.find("text \"Open games\"");
    page.find("text \"Sam · Dandân\"");
    page.find("text \"Alex · Commander · 2 open\"");
    assert!(page.take_commands().is_empty());

    page.give_input(Input::Lobbies(Vec::new()));
    assert!(page.try_find("text \"Open games\"").is_err());
    page.find("text \"Have an invite?\"");

    page.give_input(Input::Lobbies(offers));
    page.still();
    page.press("region \"Open game 2\" > button \"Join\"");
    page.still();
    assert_eq!(
        page.take_commands(),
        vec![
            SessionCommand::WatchLobbies(false),
            SessionCommand::Join {
                invite: invite.into(),
                name: String::new(),
            },
        ]
    );
}

#[test]
fn the_host_seats_the_ai_copies_the_invite_and_starts_once_every_guest_is_ready() {
    let mut page = in_room(room(0, false));
    // Reachability permits scrolling to an action. Start must stay outside the scrolling roster.
    let roster = page.find("region \"menu body\"").rect();
    assert!(page.find("button \"Start\"").rect().y >= roster.bottom());
    page.find("field \"your name\"");
    assert!(
        page.find("button \"Start\"")
            .states()
            .has(StateBits::DISABLED)
    );
    page.press("button \"Add AI\"");
    page.still();
    assert_eq!(
        page.take_commands(),
        vec![SessionCommand::AddSeat { agent: true }]
    );
    requests(&mut page);
    page.press("button \"Copy invite link\"");
    page.still();
    assert!(requests(&mut page).contains(&Request::Copy(INVITE.to_owned())));
    page.give_input(Input::Room(room(0, true)));
    page.still();
    page.press("button \"Start\"");
    page.still();
    assert_eq!(page.take_commands(), vec![SessionCommand::StartRoom]);
}

#[test]
fn a_guest_picks_a_deck_says_it_is_ready_and_leaves_with_the_close_button() {
    let mut view = room(1, false);
    view.mode = Some(super::selected("constructed"));
    view.format.clear();
    let mut page = in_room(view);
    page.find("field \"your name\"");
    page.find("text \"Sam\"");
    assert!(page.try_find("button \"Start\"").is_err());
    page.press("button \"YOUR DECK\"");
    page.still();
    page.press("menuitem \"Lands\"");
    page.still();
    assert_eq!(
        page.take_commands(),
        vec![SessionCommand::PickDeck("legacy-lands".to_owned())]
    );
    page.press("toggle \"Ready\"");
    page.still();
    assert_eq!(page.take_commands(), vec![SessionCommand::Ready(true)]);
    page.press("button \"close\"");
    page.still();
    assert_eq!(
        page.take_commands(),
        vec![
            SessionCommand::LeaveRoom,
            SessionCommand::WatchLobbies(true)
        ]
    );
    page.find("button \"Host game\"");
}

#[test]
fn a_join_refused_for_another_version_offers_update_once_a_newer_one_is_ready() {
    let mut page = in_room(room(1, false));
    page.give_input(Input::Failure(Failure::VersionMismatch));
    page.still();
    assert!(page.try_find("button \"Update\"").is_err());
    page.give_input(Input::UpdateReady(true));
    page.still();
    requests(&mut page);
    page.press("button \"Update\"");
    page.still();
    assert!(requests(&mut page).contains(&Request::UpdateNow));
}

#[test]
fn host_backing_out_of_room_keeps_parent_stack_and_ignores_background_room_updates() {
    let mut page = multiplayer();
    page.press("button \"Host game\"");
    page.still();
    assert_eq!(
        page.take_commands(),
        vec![SessionCommand::WatchLobbies(false)]
    );

    page.press("button \"Constructed\"");
    page.still();
    assert!(matches!(
        page.take_commands().as_slice(),
        [SessionCommand::OpenRoom(_)]
    ));

    // Initial RoomView after hosting opens Page::Room on top of HostGame.
    let mut connecting = room(0, false);
    connecting.invite.clear();
    page.give_input(Input::Room(connecting));
    page.still();
    page.find("button \"Start\"");

    // Pressing X returns to HostGame, and a subsequent RoomView (e.g. invite ready)
    // does not pop Page::Room back on top of it.
    page.press("button \"close\"");
    page.still();
    page.find("button \"Constructed\"");
    assert!(page.try_find("button \"Start\"").is_err());

    page.give_input(Input::Room(room(0, false)));
    page.still();
    page.find("button \"Constructed\"");
    assert!(page.try_find("button \"Start\"").is_err());

    // Pressing X again returns to Multiplayer, and another RoomView keeps Multiplayer visible.
    page.press("button \"close\"");
    page.still();
    assert_eq!(
        page.take_commands(),
        vec![SessionCommand::WatchLobbies(true)]
    );
    page.find("button \"Host game\"");

    page.give_input(Input::Room(room(0, true)));
    page.still();
    page.find("button \"Host game\"");
    assert!(page.try_find("button \"Start\"").is_err());

    // Pressing X once more returns to Home, and background RoomViews still stay on Home.
    page.press("button \"close\"");
    page.still();
    assert_eq!(
        page.take_commands(),
        vec![SessionCommand::WatchLobbies(false)]
    );
    page.find("button \"Multiplayer\"");

    page.give_input(Input::Room(room(0, false)));
    page.still();
    page.find("button \"Multiplayer\"");
    assert!(page.try_find("button \"Start\"").is_err());
}

#[test]
fn host_resuming_open_room_from_multiplayer_opens_room_and_backs_out_to_multiplayer_then_home() {
    let mut page = multiplayer();
    page.press("button \"Host game\"");
    page.still();
    page.take_commands();
    page.press("button \"Constructed\"");
    page.still();
    page.take_commands();

    page.give_input(Input::Room(room(0, false)));
    page.still();
    page.find("button \"Start\"");

    // Back out to HostGame, then to Multiplayer.
    page.press("button \"close\"");
    page.still();
    page.find("button \"Constructed\"");
    page.press("button \"close\"");
    page.still();
    page.take_commands();

    // Resume on Multiplayer sends ResumeRoom and re-enters Page::Room on the next RoomView.
    page.give_input(Input::Multiplayer {
        rejoin: None,
        resumable: true,
    });
    page.still();
    page.press("button \"Resume\"");
    page.still();
    assert_eq!(
        page.take_commands(),
        vec![
            SessionCommand::WatchLobbies(false),
            SessionCommand::ResumeRoom,
        ]
    );

    page.give_input(Input::Room(room(0, true)));
    page.still();
    page.find("button \"Start\"");

    // Closing from the resumed Room returns to Multiplayer, then Home.
    page.press("button \"close\"");
    page.still();
    assert_eq!(
        page.take_commands(),
        vec![SessionCommand::WatchLobbies(true)]
    );
    page.find("button \"Host game\"");

    page.press("button \"close\"");
    page.still();
    assert_eq!(
        page.take_commands(),
        vec![SessionCommand::WatchLobbies(false)]
    );
    page.find("button \"Multiplayer\"");
}

#[test]
fn two_seat_room_top_aligns_roster_and_sizes_start_button_comfortably() {
    let two_seat = RoomView {
        mode: None,
        options: vellum_protocol::MatchOptions::default(),
        format: "constructed".to_owned(),
        invite: INVITE.to_owned(),
        seats: vec![
            seat(
                SeatPlayer::Host {
                    name: String::new(),
                },
                Some("legacy-jeskai-control"),
                true,
            ),
            seat(SeatPlayer::Open, None, false),
        ],
        you: 0,
        state: RoomState::Gathering,
        supplement: None,
    };
    let mut page = in_room(two_seat);
    let body = page.find("region \"menu body\"").rect();
    let seat_one = page.find("region \"seat 1\"").rect();
    // Top padding inside the card body is space::M (10 pt); no centering spacer should push the
    // first seat down the page.
    assert!(
        seat_one.y - body.y <= 20.0,
        "expected seat 1 near top of menu body, got offset {} (body.y={}, seat_1.y={})",
        seat_one.y - body.y,
        body.y,
        seat_one.y,
    );
    let start = page.find("button \"Start\"").rect();
    assert!(start.y >= body.bottom());
    assert!(
        start.height >= 48.0,
        "expected taller Start button (>= 48 pt), got {}x{}",
        start.width,
        start.height,
    );
    assert!(
        start.width < body.width * 0.5,
        "expected narrower Start button (< half body width {}), got {}x{}",
        body.width,
        start.width,
        start.height,
    );
    page.press("button \"Copy invite link\"");
    page.still();
    page.find("button \"Copied\"");
    page.find("button \"Add AI\"");
}

// The generic checks allow controls with different widths and heights. The three
// Multiplayer controls should form one column at the top of the menu body.
#[test]
fn multiplayer_controls_stack_at_the_same_size_across_windows() {
    for (width, height, scale, bottom) in [
        (2560.0, 1440.0, 1.5, 0.0),
        (1180.0, 820.0, 2.0, 25.0),
        (780.0, 360.0, 2.0, 0.0),
    ] {
        let mut page = multiplayer();
        page.resize(Window {
            size: Size { width, height },
            scale,
            safe_area: Insets {
                bottom,
                ..Insets::default()
            },
            keyboard: 0.0,
            size_class: None,
        });
        page.still();
        let body = page.find("region \"menu body\"").rect();
        let host = page.find("button \"Host game\"").rect();
        assert!((0.0..=20.0).contains(&(host.y - body.y)));
        let field = page.find("field \"invite\"").rect();
        let join = page.find("button \"Join game\"").rect();
        assert!(
            (host.height - join.height).abs() <= 4.0,
            "Host game ({host:?}) should match Join game ({join:?}) at {width}x{height}@{scale}",
        );
        assert!(
            (host.height - field.height).abs() <= 4.0,
            "Host game ({host:?}) should match the invite field ({field:?}) at {width}x{height}@{scale}",
        );
        assert!(host.height >= 40.0 && join.height >= 40.0);

        assert!(host.bottom() < field.y && field.bottom() < join.y);
        for control in [field, join] {
            assert!((host.x - control.x).abs() <= 1.0);
            assert!((host.width - control.width).abs() <= 1.0);
        }

        // Rejoin, Resume and Open games follow the invite controls.
        page.give_input(Input::Multiplayer {
            rejoin: Some("Sam".into()),
            resumable: true,
        });
        page.give_input(Input::Lobbies(vec![LobbyOffer {
            invite: "dandan-invite".into(),
            host: "Sam".into(),
            format: "dandan".into(),
            open_seats: 1,
            seats: 2,
        }]));
        page.still();
        let rejoin = page.find("button \"Rejoin Sam\"").rect();
        let resume = page.find("button \"Resume\"").rect();
        let open = page.find("text \"Open games\"").rect();
        assert!(rejoin.y >= join.bottom());
        assert!(resume.y >= rejoin.bottom());
        assert!(open.y >= resume.bottom());
    }
}

fn assert_invite_contained(page: &mut Page, stage: &str) {
    let field = page.find("field \"invite\"");
    let rect = field.rect();
    let index = field.index;
    let frame = page.frame();
    let mut saw_line = false;
    for line in &frame.lines {
        if line.element == index {
            saw_line = true;
            assert!(
                rect.encloses(line.rect, 0.5),
                "{stage}: line {:?} escapes field {:?}",
                line.rect,
                rect
            );
        }
    }
    assert!(saw_line, "{stage}: expected a visible text line in field");
    let clip_count = frame.clips.len();
    for draw in &frame.draws[frame.layer as usize..] {
        if draw.material == Material::Panel as u8
            && (draw.tint == color::TYPE || draw.tint == color::CYAN_SOFT)
        {
            assert!(
                draw.clip() > 0 && (draw.clip() as usize) <= clip_count,
                "{stage}: editing mark must be clipped to the field content box"
            );
        }
    }
}

pub(super) fn ipad_window() -> Window {
    Window {
        size: Size {
            width: 1180.0,
            height: 820.0,
        },
        scale: 2.0,
        safe_area: Insets {
            bottom: 25.0,
            ..Insets::default()
        },
        keyboard: 0.0,
        size_class: None,
    }
}

// Generic checks cannot verify that editing and submitting a scrolled invite
// preserves the complete value across keyboard and pointer submission.
#[test]
fn long_invite_stays_inside_the_field_while_scrolling_editing_and_joining() {
    let mut page = multiplayer();
    page.resize(ipad_window());
    page.still();
    let before_height = page.find("field \"invite\"").rect().height;
    page.press("field \"invite\"");
    page.give_input(Input::Device(DeviceInput::Paste(INVITE.to_owned())));
    page.still();

    let field_rect = page.find("field \"invite\"").rect();
    let join_rect = page.find("button \"Join game\"").rect();
    assert!(
        (field_rect.height - before_height).abs() <= 1.0,
        "a single-line invite field should not wrap taller: {before_height} -> {}",
        field_rect.height
    );
    assert!(field_rect.bottom() < join_rect.y);

    assert_invite_contained(&mut page, "pasted at end");
    page.key(KeyCode::Home);
    page.still();
    assert_invite_contained(&mut page, "scrolled to start");
    page.key(KeyCode::End);
    page.chord("Shift+ArrowLeft");
    page.chord("Shift+ArrowLeft");
    page.still();
    assert_invite_contained(&mut page, "selected at end");

    // Edit at the end and submit with Enter (keyboard submission).
    page.key(KeyCode::ArrowRight);
    page.key(KeyCode::Backspace);
    page.give_input(Input::Device(DeviceInput::Text(
        kit_ui::input::TextChange::Insert("Z".to_owned()),
    )));
    page.still();
    let edited = format!("{}Z", &INVITE[..INVITE.len() - 1]);
    assert_eq!(page.field("invite").text, edited);
    assert_invite_contained(&mut page, "edited at end");

    page.key(KeyCode::Enter);
    page.still();
    assert_eq!(
        page.take_commands(),
        vec![
            SessionCommand::WatchLobbies(false),
            SessionCommand::Join {
                invite: edited.clone(),
                name: String::new(),
            },
        ]
    );

    page.press("button \"Cancel\"");
    page.still();
    page.take_commands();

    // Re-focus, restore the original full value, unfocus, and submit via the Join button.
    page.press("field \"invite\"");
    page.chord("Cmd+A");
    page.give_input(Input::Device(DeviceInput::Paste(INVITE.to_owned())));
    page.key(KeyCode::Escape);
    page.still();
    assert_invite_contained(&mut page, "unfocused with full invite");
    page.press("button \"Join game\"");
    page.still();
    assert_eq!(
        page.take_commands(),
        vec![
            SessionCommand::WatchLobbies(false),
            SessionCommand::Join {
                invite: INVITE.into(),
                name: String::new(),
            },
        ]
    );
}

fn two_seat_room(format: &str, second: SeatView) -> RoomView {
    RoomView {
        mode: None,
        options: vellum_protocol::MatchOptions::default(),
        format: format.to_owned(),
        invite: INVITE.to_owned(),
        seats: vec![
            seat(
                SeatPlayer::Host { name: "Sam".into() },
                (format != "dandan").then_some("legacy-lands"),
                false,
            ),
            second,
        ],
        you: 0,
        state: RoomState::Gathering,
        supplement: None,
    }
}

#[test]
fn host_hides_invite_and_add_ai_when_guest_or_ai_fills_the_room_and_restores_them_on_removal() {
    let open = || two_seat_room("constructed", seat(SeatPlayer::Open, None, false));
    let guest_ready = two_seat_room(
        "constructed",
        seat(
            SeatPlayer::Guest {
                name: "Butterfly".into(),
            },
            Some("legacy-doomsday"),
            true,
        ),
    );
    let ai_seat = two_seat_room("constructed", seat(SeatPlayer::Agent, None, true));

    let mut page = in_room(open());
    page.find("button \"Copy invite link\"");
    page.find("button \"Add AI\"");
    assert!(
        !page
            .find("button \"Add seat\"")
            .states()
            .has(StateBits::DISABLED)
    );

    // Guest fills the seat and marks ready: Copy invite link and Add AI disappear.
    page.give_input(Input::Room(guest_ready));
    page.still();
    assert!(page.try_find("button \"Copy invite link\"").is_err());
    assert!(page.try_find("button \"Copied\"").is_err());
    assert!(page.try_find("button \"Add AI\"").is_err());
    assert!(
        !page
            .find("button \"Add seat\"")
            .states()
            .has(StateBits::DISABLED)
    );
    assert!(
        !page
            .find("button \"Start\"")
            .states()
            .has(StateBits::DISABLED)
    );

    // Reopening the seat restores Copy invite link and Add AI.
    page.give_input(Input::Room(open()));
    page.still();
    page.find("button \"Copy invite link\"");
    page.find("button \"Add AI\"");

    // AI fills the seat: Copy invite link and Add AI disappear, AI row stays compact.
    page.give_input(Input::Room(ai_seat));
    page.still();
    assert!(page.try_find("button \"Copy invite link\"").is_err());
    assert!(page.try_find("button \"Add AI\"").is_err());
    assert!(
        !page
            .find("button \"Add seat\"")
            .states()
            .has(StateBits::DISABLED)
    );
    assert!(
        !page
            .find("button \"Start\"")
            .states()
            .has(StateBits::DISABLED)
    );
    page.find("region \"seat 2\" > button \"Remove seat\"");

    // Removing the AI reopens the seat and restores Copy invite link and Add AI.
    page.give_input(Input::Room(open()));
    page.still();
    page.find("button \"Copy invite link\"");
    page.find("button \"Add AI\"");
}

#[test]
fn dandan_and_commander_follow_the_same_vacant_seat_rule() {
    // Fixed two-seat Dandân: no Add seat in either state; invite and Add AI only when open.
    let mut page = in_room(two_seat_room("dandan", seat(SeatPlayer::Open, None, false)));
    page.find("button \"Copy invite link\"");
    page.find("button \"Add AI\"");
    assert!(page.try_find("button \"Add seat\"").is_err());

    page.give_input(Input::Room(two_seat_room(
        "dandan",
        seat(SeatPlayer::Agent, None, true),
    )));
    page.still();
    assert!(page.try_find("button \"Copy invite link\"").is_err());
    assert!(page.try_find("button \"Add AI\"").is_err());
    assert!(page.try_find("button \"Add seat\"").is_err());

    // Commander with a vacancy shows invite and Add AI inside the open seat and Add seat below.
    let commander_open = RoomView {
        mode: None,
        options: vellum_protocol::MatchOptions::default(),
        format: "commander".to_owned(),
        invite: INVITE.to_owned(),
        seats: vec![
            seat(
                SeatPlayer::Host { name: "Sam".into() },
                Some("commander-adeline"),
                false,
            ),
            seat(
                SeatPlayer::Guest {
                    name: "Alex".into(),
                },
                Some("commander-urza"),
                true,
            ),
            seat(SeatPlayer::Open, None, false),
            seat(SeatPlayer::Agent, None, true),
        ],
        you: 0,
        state: RoomState::Gathering,
        supplement: None,
    };
    page.give_input(Input::Room(commander_open));
    page.still();
    page.find("region \"seat 3\" > button \"Copy invite link\"");
    page.find("region \"seat 3\" > button \"Add AI\"");
    assert!(
        !page
            .find("button \"Add seat\"")
            .states()
            .has(StateBits::DISABLED)
    );

    // Once the fourth Commander seat fills, invite and Add AI disappear while Add seat remains.
    let commander_full = RoomView {
        mode: None,
        options: vellum_protocol::MatchOptions::default(),
        format: "commander".to_owned(),
        invite: INVITE.to_owned(),
        seats: vec![
            seat(
                SeatPlayer::Host { name: "Sam".into() },
                Some("commander-adeline"),
                false,
            ),
            seat(
                SeatPlayer::Guest {
                    name: "Alex".into(),
                },
                Some("commander-urza"),
                true,
            ),
            seat(
                SeatPlayer::Guest {
                    name: "Robin".into(),
                },
                Some("commander-adeline"),
                true,
            ),
            seat(SeatPlayer::Agent, None, true),
        ],
        you: 0,
        state: RoomState::Gathering,
        supplement: None,
    };
    page.give_input(Input::Room(commander_full));
    page.still();
    assert!(page.try_find("button \"Copy invite link\"").is_err());
    assert!(page.try_find("button \"Add AI\"").is_err());
    assert!(
        !page
            .find("button \"Add seat\"")
            .states()
            .has(StateBits::DISABLED)
    );
}
