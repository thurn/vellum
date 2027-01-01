//! The bug report sheet, driven through the `Page` test driver: Cmd+B or Ctrl+B freezes the
//! table and asks the host for its picture. A drag chooses the region, and Submit sends the
//! description and the AI box to the host. Once saved, the report closes and the table plays
//! on from where it froze.

mod menu;

use app_client::Input;
use app_client::command::Request;
use app_client::driver::{Duration, Page, Recording};
use app_client::{Client, Config};
use glam::Vec2;
use kit_frame::frame::{Frame, Role, StateBits, Wake};
use kit_probe::agent::{Rule, TreeOptions, locate, tree};
use kit_ui::input::Input as DeviceInput;
use kit_ui::input::{
    Button, Insets, Key, KeyCode, KeyPhase, Modifiers, Pointer, PointerKind, PointerPhase, Rect,
    Size,
};
use vellum_protocol::GameUpdate;
use vellum_protocol::ipc::FixtureMessage;
use vellum_protocol::protocol::{CardType, Side, Status, ZoneName};
use vellum_protocol::script::{Act, Table as Played, time_script};
use vellum_protocol::testing::{ScriptBuilder, ViewBuilder};

const SIZE: Size = Size {
    width: 1600.0,
    height: 900.0,
};

const FIELD: &str = "field \"description\"";
const SUBMIT: &str = "button \"Submit\"";

/// A page showing `updates` from your seat in a 1600 by 900 window.
fn page(updates: &[GameUpdate]) -> Page {
    let messages = updates.iter().map(FixtureMessage::game_update).collect();
    Page::new(
        crate::test_data::data(),
        Recording(messages).into(),
        Side::YOU,
        SIZE,
    )
    .expect("the recording plays")
}

/// The sample table, at rest.
fn sample() -> Page {
    let mut view = ViewBuilder::sample();
    view.script(ScriptBuilder::reset().build());
    let mut page = page(&[view.update()]);
    page.still();
    page
}

/// Every request the client has made since the last call.
fn requests(page: &mut Page) -> Vec<Request> {
    std::iter::from_fn(|| page.next_request()).collect()
}

/// The `SaveBug` requests the client has made since the last call to `requests`.
fn saves(page: &mut Page) -> Vec<Request> {
    (requests(page).into_iter())
        .filter(|request| matches!(request, Request::SaveBug { .. }))
        .collect()
}

/// Gives the page the mouse's primary button event `phase` at `at`.
fn mouse(page: &mut Page, phase: PointerPhase, at: Vec2) {
    page.give_input(Input::Device(DeviceInput::Pointer(Pointer {
        id: 0,
        kind: PointerKind::Mouse,
        phase,
        position: at,
        button: Button::Primary,
        wheel: Vec2::ZERO,
        modifiers: Modifiers::default(),
    })));
}

/// Opens the report with Cmd+B and waits for the region chooser.
fn open(page: &mut Page) {
    requests(page);
    page.chord("Cmd+B");
    page.still();
}

#[test]
fn the_report_shades_both_life_totals_without_hiding_them() {
    let mut page = sample();
    page.set_looking(true);
    let totals = ["player \"You 20\"", "player \"Opponent 20\""];
    let before = totals.map(|total| page.find(total).rect());

    let check = |page: &mut Page, shade| {
        for (total, rect) in totals.into_iter().zip(before) {
            assert_eq!(page.find(total).rect(), rect);
        }
        let frame = page.frame();
        let shade = locate(frame, shade).expect("the report draws its shade");
        for total in totals {
            assert_drawn_over(frame, shade as usize, |frame| {
                locate(frame, total).expect("the frozen life total is present") as usize
            });
        }
    };
    let mut on_screen = page.frame().clone();
    on_screen.sounds.clear();
    open(&mut page);
    check(&mut page, "region \"shade\"");
    // The report is drawn over the frame that was on screen at the press, unchanged.
    assert_eq!(page.frame().under.as_deref(), Some(&on_screen));
    let input_faults: Vec<_> = page
        .faults()
        .into_iter()
        .filter(|fault| matches!(fault.rule, Rule::Overlap | Rule::Reachable))
        .collect();
    assert!(input_faults.is_empty(), "{input_faults:#?}");

    let [local, _] = before;
    let start = Vec2::new(local.x - 12.0, local.y - 12.0);
    let end = Vec2::new(local.right() + 12.0, local.bottom() + 12.0);
    mouse(&mut page, PointerPhase::Down, start);
    mouse(&mut page, PointerPhase::Move, end);
    mouse(&mut page, PointerPhase::Up, end);
    page.still();
    page.find(FIELD);
    check(&mut page, "region \"shade above\"");
}

/// The whole window.
fn whole() -> Rect {
    Rect {
        x: 0.0,
        y: 0.0,
        width: SIZE.width,
        height: SIZE.height,
    }
}

/// Whether `frame` shows any of the bug report.
fn shows_report(frame: &Frame) -> bool {
    (frame.resolved.iter()).any(|element| frame.name(element.name) == "bug report")
}

/// A discard held up while the player decides whether to exile it.
fn exile_prompt() -> Page {
    use super::flat_layer::prompt_button;
    use vellum_protocol::prompt::{ButtonId, Purpose, ShapeBody};
    use vellum_protocol::protocol::{Kind, StackItem, Status};
    use vellum_protocol::testing::prompt;

    let mut view = ViewBuilder::sample();
    let card = view.card(ZoneName::Graveyard, Side::YOU, "Oust").slot;
    let converter = view
        .card(ZoneName::Battlefield, Side::YOU, "Currency Converter")
        .slot;
    view.script(ScriptBuilder::reset().build());
    let mut update = view.update();
    let Input::Update(deciding) = super::flat_layer::deciding(prompt(
        Purpose::Move,
        "Exile that card from your graveyard?",
        vec![
            prompt_button(ButtonId::Option { index: 0 }, "Take Action", true),
            prompt_button(ButtonId::Option { index: 1 }, "Decline", false),
        ],
        ShapeBody::YesNo {
            about: vec![card],
            places: None,
        },
    )) else {
        unreachable!("the sample prompt is a game update");
    };
    update.view.status = deciding.view.status;
    if let Status::Deciding { decision } = &mut update.view.status {
        decision.kind = Kind::YesNo;
        decision.cancellable = false;
        decision.resolving = Some(StackItem::Ability {
            door: None,
            source: Some(converter),
            ability: 0,
            granted: false,
            name: "Currency Converter".to_owned(),
            triggered: true,
            taps_to_pay: None,
            chapter: None,
            chapters: None,
            crew: None,
            station: false,
            speed: None,
            party: None,
            related_object: None,
            cycling: false,
            firebending: false,
            nth: 0,
            text: None,
            title: None,
            controller: Side::YOU,
            targets: Vec::new(),
            x: Some(0),
            count: 1,
        });
    }
    let mut page = page(&[update]);
    page.still();
    page
}

#[test]
fn the_exile_question_keeps_the_action_dock_width() {
    let mut page = exile_prompt();
    page.find("ability \"Currency Converter\"");
    let title = page
        .find("text \"Exile that card from your graveyard?\"")
        .rect();
    let decline = page.find("button \"Decline\"").rect();
    let action = page.find("button \"Take Action\"").rect();
    assert!((action.width - 250.0).abs() < 0.01, "{action:?}");
    assert!((decline.width - action.width).abs() < 0.01, "{decline:?}");
    assert!((title.width - action.width).abs() < 0.01, "{title:?}");
    assert!((title.height - 59.8).abs() < 0.1, "{title:?}");
}

#[test]
fn the_bug_report_paints_over_a_card_held_up_by_the_prompt() {
    let mut page = exile_prompt();
    let card = "card \"Oust\"";
    // The frame on screen at the press is held beneath the report, so it records its owners.
    page.set_looking(true);
    let before = page.find(card).rect();
    open(&mut page);
    assert_eq!(page.find(card).rect(), before);
    let frame = page.frame();
    // The tray shade has the same name. Use the shade belonging to the bug reporter.
    let shade = (frame.resolved.iter().enumerate())
        .rfind(|(_, node)| frame.name(node.name) == "shade")
        .expect("the reporter draws a shade")
        .0;
    assert_drawn_over(frame, shade, |frame| {
        super::flat_layer::find(frame, Role::Card, "Oust")
    });

    page.press("button \"Whole window\"");
    page.still();
    let frame = page.frame();
    let panel = super::flat_layer::find(frame, Role::Region, "Report bug");
    assert_drawn_over(frame, panel, |frame| {
        super::flat_layer::find(frame, Role::Card, "Oust")
    });
    page.find(FIELD);
}

/// The report draws `front`, an element of `frame`, over the frame held beneath it (`Frame::under`),
/// in which `behind` finds the element it paints over, and paints nothing of that element itself.
fn assert_drawn_over(frame: &Frame, front: usize, behind: impl Fn(&Frame) -> usize) {
    let under = (frame.under.as_deref()).expect("the report is drawn over the frame held beneath");
    assert!(frame.over_under(), "the report draws only its overlay");
    let front = u32::try_from(front).unwrap();
    assert!(
        frame.owners.contains(&front),
        "the reporter paints over the held frame"
    );
    let held = u32::try_from(behind(under)).unwrap();
    assert!(
        under.owners.contains(&held),
        "the held frame paints the element"
    );
    let behind = u32::try_from(behind(frame)).unwrap();
    assert!(
        !frame.owners.contains(&behind),
        "only the held frame paints the element"
    );
    let order: Vec<_> = frame.paint_order().collect();
    let position = |owner| order.iter().position(|&index| index == owner).unwrap();
    assert!(
        position(front) > position(behind),
        "the probe must report the same paint order"
    );
}

#[test]
fn the_two_frames_after_cmd_b_are_the_frame_on_screen_at_the_press() {
    // The host reads back one of them for the report's picture. Opening the report clears
    // hover and focus and freezes the table, so a frame built afterwards could lose what the
    // player was reporting: both must be the frame that was on screen, without its sounds,
    // which already played.
    let mut client = Client::new(crate::test_data::data(), Config::LARGEST);
    client.handle(Input::Device(DeviceInput::Surface {
        size: SIZE,
        scale: 1.0,
        safe_area: Insets::default(),
    }));
    let mut view = ViewBuilder::sample();
    view.script(ScriptBuilder::reset().build());
    client.handle(Input::Update(Box::new(view.update())));
    let mut on_screen = client.frame(0).clone();
    on_screen.sounds.clear();
    let command = Modifiers {
        command: true,
        ..Modifiers::default()
    };
    for phase in [KeyPhase::Down, KeyPhase::Up] {
        client.handle(Input::Device(DeviceInput::Key(Key {
            code: KeyCode::B,
            phase,
            modifiers: command,
        })));
    }
    for tick in 1..=2 {
        let mut held = client.frame(tick * 16_000_000).clone();
        assert!(!shows_report(&held), "frame {tick}");
        // The last of them also keeps itself beneath the frames to come, which draws nothing.
        held.under = None;
        assert!(
            held == on_screen,
            "frame {tick} is the frame on screen at the press"
        );
        assert_eq!(
            client.wake(),
            Wake::Now,
            "the host is asked for the next frame"
        );
    }
    let chooser = client.frame(48_000_000);
    assert!(shows_report(chooser), "then the region chooser");
    // This client has no host to deliver its glyphs, so the frame on screen lacks them. It is
    // not held beneath the chooser, which would show it without them for as long as the report
    // is open: the chooser draws over the table built afresh.
    assert!(!on_screen.undrawn.is_empty());
    assert!(chooser.under.is_none() && !chooser.over_under());
    client.handle(Input::Device(DeviceInput::Key(Key {
        code: KeyCode::Escape,
        phase: KeyPhase::Down,
        modifiers: Modifiers::default(),
    })));
    let closed = client.frame(64_000_000);
    assert!(!shows_report(closed), "Escape closes the report");
    assert!(closed.under.is_none() && !closed.over_under());
}

#[test]
fn the_opening_header_stays_clear_in_the_bug_report_picture() {
    use super::{elements::key, flat_layer::find};
    use kit_base::tokens::ratio::OPENING_HUD_OPACITY;
    use kit_ui::input::Window;

    let mut view = ViewBuilder::new();
    for _ in 0..7 {
        view.card(ZoneName::Hand, Side::YOU, "Island");
    }
    view.script(ScriptBuilder::reset().build());
    let mut opening = view.update();
    opening.view.turn.number = 0;
    opening.view.turn.starting = Some(Side::OPPONENT);
    opening.view.status = Status::Thinking;
    let mut page = Page::in_window(
        crate::test_data::data(),
        Recording(vec![FixtureMessage::game_update(&opening)]).into(),
        Side::YOU,
        Window {
            size: Size {
                width: 1728.0,
                height: 1117.0,
            },
            scale: 2.0,
            ..Window::default()
        },
    )
    .expect("the opening plays");
    page.still();
    let now = page.now();
    let (client, _) = page.host_assets();

    let check_header = |frame: &Frame| {
        let printed = tree(frame, &TreeOptions::default()).expect("a whole tree prints");
        assert!(printed.contains("text \"On the draw\""), "{printed}");
        assert!(printed.contains("text \"Opening hand\""), "{printed}");
        assert!(printed.contains("player \"You 20\""), "{printed}");
        assert!(!printed.contains("player \"Opponent 20\""), "{printed}");
        let coin = &frame.resolved[find(frame, Role::Region, "opening coin")];
        let label = &frame.resolved[find(frame, Role::Text, "On the draw")];
        let coin_right = coin
            .corners
            .iter()
            .map(|corner| corner.x)
            .fold(f32::MIN, f32::max);
        let label_left = label
            .corners
            .iter()
            .map(|corner| corner.x)
            .fold(f32::MAX, f32::min);
        assert!(coin_right < label_left, "{printed}");
        assert!(!printed.contains("text \"1\""), "{printed}");
        let orb = &frame.resolved[find(frame, Role::Region, "opponent's orb")];
        let total = &frame.resolved[find(frame, Role::Player, "You 20")];
        assert!((orb.opacity - OPENING_HUD_OPACITY).abs() < f32::EPSILON);
        assert!(total.opacity < OPENING_HUD_OPACITY);
    };
    check_header(client.frame(now));
    client.handle(key(
        KeyCode::B,
        Modifiers {
            command: true,
            ..Modifiers::default()
        },
    ));
    // The host reads the second frame. Both frames should retain the same HUD visibility.
    check_header(client.frame(now + 16_000_000));
    check_header(client.frame(now + 32_000_000));
    client.handle(key(KeyCode::Escape, Modifiers::default()));
    check_header(client.frame(now + 48_000_000));

    client.handle(Input::Update(Box::new(view.update())));
    // The opening is over as soon as the newest view leaves it, and the orbs fade back in with
    // the screen's transition, so the frames run until the client asks for no more.
    let mut at = now + 64_000_000;
    while {
        client.frame(at);
        client.wake() != Wake::Never
    } {
        at += 16_000_000;
    }
    let frame = client.frame(at);
    let printed = tree(frame, &TreeOptions::default()).expect("a whole tree prints");
    assert!(!printed.contains("text \"Opening hand\""), "{printed}");
    assert!(printed.contains("player \"Opponent 20\""), "{printed}");
    let orb = &frame.resolved[find(frame, Role::Region, "opponent's orb")];
    assert!((orb.opacity - 1.0).abs() < f32::EPSILON);
}

#[test]
fn over_a_prompt_the_report_covers_the_whole_window() {
    // The game screen's top element is the prompt bar, no larger than its buttons; the report
    // is anchored to the window's corner rather than laid out inside the bar.
    let mut client = super::flat_layer::client();
    client.handle(super::flat_layer::deciding(super::flat_layer::prompt(
        "Pay {1}{U}.",
    )));
    client.frame(0);
    let command = Modifiers {
        command: true,
        ..Modifiers::default()
    };
    for phase in [KeyPhase::Down, KeyPhase::Up] {
        client.handle(Input::Device(DeviceInput::Key(Key {
            code: KeyCode::B,
            phase,
            modifiers: command,
        })));
    }
    let mut printed = String::new();
    for tick in 1..=4 {
        let frame = client.frame(tick * 16_000_000);
        printed = tree(frame, &TreeOptions::default()).expect("a whole tree prints");
    }
    let line = (printed.lines())
        .find(|line| line.contains("region \"bug report\""))
        .unwrap_or_else(|| panic!("the report shows: {printed}"));
    assert!(line.contains(" 0,0 1440x900"), "{line}");
}

#[test]
fn the_report_keeps_mouse_and_keyboard_input_off_the_frozen_prompt() {
    use super::elements::key;
    use super::flat_layer::{centre, client, deciding, find, pointer, prompt};

    let mut client = client();
    client.handle(deciding(prompt("Pay {1}{U}")));
    let frame = client.frame(0);
    let cancel = centre(frame, find(frame, Role::Button, "Cancel"));
    client.handle(key(
        KeyCode::B,
        Modifiers {
            command: true,
            ..Modifiers::default()
        },
    ));
    client.frame(1);
    client.frame(2);
    client.frame(3);
    client.handle(key(KeyCode::Enter, Modifiers::default()));
    let frame = client.frame(4);
    find(frame, Role::Field, "description");

    client.handle(pointer(PointerPhase::Down, cancel));
    client.handle(pointer(PointerPhase::Up, cancel));
    assert_eq!(client.next_command(), None, "the report owns the click");

    for now in 5..15 {
        client.handle(key(KeyCode::Tab, Modifiers::default()));
        let frame = client.frame(now);
        let cancel = &frame.resolved[find(frame, Role::Button, "Cancel")];
        assert!(!cancel.state.has(StateBits::FOCUSED), "the report owns Tab");
    }
}

#[test]
fn a_targeting_arrow_stays_frozen_during_region_selection() {
    use game_probe::story::{Body, Story};

    let catalog = app_client::stories::embedded();
    let source = catalog
        .iter()
        .find(|source| source.name == "story/app_screens/bug-report-over-game")
        .expect("the reporter story");
    let story = Story::parse(&source.text).expect("the reporter story parses");
    let Body::Capture { capture, .. } = story.body else {
        panic!("the embedded reporter story is a capture");
    };
    let mut page = Page::new(
        crate::test_data::data(),
        Recording(capture.messages).into(),
        Side::YOU,
        SIZE,
    )
    .expect("the reporter story plays");
    page.still();

    // While the report is open, the table's arrows are drawn in the frame held beneath it
    // (`Frame::under`): the table built afresh under an open sheet draws none.
    let aim = |page: &mut Page| {
        let frame = page.frame();
        let frame = frame.under.as_deref().unwrap_or(frame);
        let index = locate(frame, "arrow \"hostile-target\"").expect("the aim is drawn");
        frame.resolved[index as usize].corners
    };
    let before = Vec2::new(800.0, 670.0);
    page.move_to(before);
    let frozen = aim(&mut page);
    assert_eq!(frozen[3], before, "the live arrow aims at the mouse");
    let source = "card \"Jace, Wielder of Mysteries\"";
    let card = page.find(source).rect();

    open(&mut page);
    page.find("text \"Drag to select\"");
    assert_eq!(aim(&mut page), frozen, "opening the report keeps the aim");
    let start = Vec2::new(300.0, 200.0);
    mouse(&mut page, PointerPhase::Down, start);
    for end in [Vec2::new(500.0, 260.0), Vec2::new(700.0, 400.0)] {
        mouse(&mut page, PointerPhase::Move, end);
        assert_eq!(
            page.find("region \"region\"").rect(),
            Rect {
                x: start.x,
                y: start.y,
                width: end.x - start.x,
                height: end.y - start.y,
            },
            "the selection follows the mouse"
        );
        assert_eq!(page.find(source).rect(), card, "the table stays in place");
        assert_eq!(aim(&mut page), frozen, "the arrow keeps its whole curve");
    }

    page.key(KeyCode::Escape);
    assert!(page.try_find("region \"bug report\"").is_err());
    page.find("text \"Choose a target.\"");
    let after = Vec2::new(800.0, 135.0);
    page.move_to(after);
    assert_eq!(aim(&mut page)[3], after, "the live arrow tracks again");
}

#[test]
fn ctrl_b_freezes_the_table_then_a_drag_chooses_the_region_and_submit_sends_it() {
    let mut page = sample();
    requests(&mut page);
    page.chord("Ctrl+B");
    assert_eq!(requests(&mut page), vec![Request::FreezeFrame]);
    page.still();
    page.find("text \"Drag to select\"");

    mouse(&mut page, PointerPhase::Down, Vec2::new(300.0, 200.0));
    mouse(&mut page, PointerPhase::Move, Vec2::new(500.0, 260.0));
    mouse(&mut page, PointerPhase::Move, Vec2::new(700.0, 400.0));
    let region = page.find("region \"region\"").rect();
    assert_eq!((region.width, region.height), (400.0, 200.0), "{region:?}");
    mouse(&mut page, PointerPhase::Up, Vec2::new(700.0, 400.0));
    page.still();

    assert!(
        page.find(SUBMIT).states().has(StateBits::DISABLED),
        "nothing is described yet"
    );
    page.type_text(FIELD, "the angel never untapped");
    page.still();
    page.press(SUBMIT);
    assert_eq!(
        saves(&mut page),
        vec![Request::SaveBug {
            description: "the angel never untapped".to_owned(),
            ai: false,
            region: Rect {
                x: 300.0,
                y: 200.0,
                width: 400.0,
                height: 200.0,
            },
            window: SIZE,
        }]
    );
    page.find("button \"Saving…\"");
}

#[test]
fn a_click_takes_the_whole_window_and_cmd_return_submits_an_ai_play() {
    let mut page = sample();
    open(&mut page);
    mouse(&mut page, PointerPhase::Down, Vec2::new(800.0, 450.0));
    mouse(&mut page, PointerPhase::Up, Vec2::new(802.0, 451.0));
    page.still();
    page.press("toggle \"AI play error?\"");
    assert!(
        page.find("toggle \"AI play error?\"")
            .states()
            .has(StateBits::SELECTED)
    );
    // The description field took the focus as the form opened.
    page.give_input(Input::Device(DeviceInput::Text(
        kit_ui::input::TextChange::Insert("attacked into a wrath".to_owned()),
    )));
    page.give_input(Input::Device(DeviceInput::Surface {
        size: Size {
            width: SIZE.height,
            height: SIZE.width,
        },
        scale: 2.0,
        safe_area: Insets::default(),
    }));
    page.still();
    page.chord("Cmd+Return");
    assert_eq!(
        saves(&mut page),
        vec![Request::SaveBug {
            description: "attacked into a wrath".to_owned(),
            ai: true,
            region: whole(),
            window: SIZE,
        }]
    );
}

#[test]
fn enter_sends_the_report_and_shift_enter_breaks_the_line() {
    let mut page = sample();
    open(&mut page);
    page.press("button \"Whole window\"");
    page.still();
    // With an empty description Enter does nothing, as the disabled send button does.
    page.chord("Return");
    page.still();
    assert_eq!(saves(&mut page), Vec::<Request>::new());
    page.type_text(FIELD, "first");
    page.chord("Shift+Return");
    page.give_input(Input::Device(DeviceInput::Text(
        kit_ui::input::TextChange::Insert("second".to_owned()),
    )));
    page.still();
    assert_eq!(saves(&mut page), Vec::<Request>::new());
    page.chord("Return");
    let sent = saves(&mut page);
    assert!(
        matches!(&sent[..], [Request::SaveBug { description, .. }] if description == "first\nsecond"),
        "{sent:?}"
    );
}

#[test]
fn saved_shows_then_closes_and_an_error_lets_the_player_try_again() {
    let mut page = sample();
    open(&mut page);
    page.press("button \"Whole window\"");
    page.still();
    page.type_text(FIELD, "x");
    page.press(SUBMIT);
    page.give_input(Input::BugSaved(Err("The disk is full.".to_owned())));
    page.still();
    page.find("text \"The disk is full.\"");
    assert!(!page.find(SUBMIT).states().has(StateBits::DISABLED));

    page.press(SUBMIT);
    page.give_input(Input::BugSaved(Ok(())));
    page.find("text \"Saved\"");
    page.step(Duration::from_millis(1000));
    assert!(page.try_find("region \"bug report\"").is_err(), "it closed");
}

#[test]
fn escape_or_the_close_button_closes_the_report_at_any_stage() {
    let mut page = sample();
    open(&mut page);
    page.key(KeyCode::Escape);
    assert!(page.try_find("region \"bug report\"").is_err());

    open(&mut page);
    page.key(KeyCode::Space);
    page.still();
    page.find(FIELD);
    page.press("button \"Close\"");
    assert!(page.try_find("region \"bug report\"").is_err());
    // Opened again, the report starts empty.
    open(&mut page);
    page.key(KeyCode::Space);
    page.still();
    assert_eq!(page.field("description").text, "");
}

#[test]
fn the_table_stays_frozen_while_the_report_is_open_and_plays_on_after() {
    let mut builder = ViewBuilder::new();
    let plains = builder.card(ZoneName::Battlefield, Side::YOU, "Plains");
    plains.types = vec![CardType::Land];
    let slot = plains.slot;
    let mut before = builder.update();
    before.view.script = Some(ScriptBuilder::reset().build());
    let mut after = before.clone();
    let object = (after.view.objects.iter_mut())
        .find(|object| object.slot == slot)
        .expect("the land is in the view");
    object.tapped = true;
    let object = object.clone();
    let mut script = ScriptBuilder::default().beat([Act::Tap { object }]).build();
    script.timing = time_script(&script, &Played::of(&before.view));
    after.view.script = Some(script);

    let mut page = page(&[before, after]);
    let land = "card \"Plains\"";
    let at_rest = page.find(land).rect();
    // The second view comes once the first has rested; into the tap's turn, then frozen there.
    let mut moved = at_rest;
    for _ in 0..400 {
        page.step(Duration::from_millis(10));
        moved = page.find(land).rect();
        if moved != at_rest {
            break;
        }
    }
    assert_ne!(moved, at_rest, "the tap has begun");
    // The report keeps the screen the frozen frame drew, though its prompt waited for the
    // script: once the whole screen was left out, and each life total stood bare over the
    // table, without its orb. The generic checks judge one frame alone, so none of them can
    // see that an element the frame before drew is gone.
    let orbs = ["region \"your orb\"", "region \"opponent's orb\""];
    let orbs_before = orbs.map(|orb| page.find(orb).rect());
    page.chord("Cmd+B");
    let frozen = page.find(land).rect();
    assert_eq!(
        orbs.map(|orb| page.find(orb).rect()),
        orbs_before,
        "both orbs stay under the report"
    );
    page.step(Duration::from_millis(3000));
    assert_eq!(
        page.find(land).rect(),
        frozen,
        "nothing moves while it is open"
    );
    // The report shows though the table, frozen mid-script, has not settled.
    page.find("text \"Drag to select\"");
    let (_, _, moving) = page.position();
    assert!(!moving, "a frozen table asks for no frames");

    page.key(KeyCode::Escape);
    page.step(Duration::from_millis(1));
    let resumed = page.find(land).rect();
    assert!(
        (resumed.x - frozen.x).abs() < 4.0 && (resumed.width - frozen.width).abs() < 4.0,
        "the tap goes on from where it froze, not from its end: {frozen:?} then {resumed:?}"
    );
    page.still();
    assert_ne!(page.find(land).rect(), frozen, "and plays to its end");
}

/// Ctrl+B over a hovered card keeps the card's inspector on screen, so that the report's
/// picture shows what the player was reading. The report's shade takes the pointer from the
/// table, which hid the inspector before (the player's report, replayed from its capture).
#[test]
fn the_report_keeps_the_hovered_cards_inspector() {
    use game_probe::story::{Body, Story};

    let source = include_str!("../../../game_table/stories/bug-report-keeps-inspector.story");
    let Body::Capture { capture, .. } = Story::parse(source).expect("the story parses").body else {
        panic!("the story is a capture");
    };
    let mut page = Page::new(
        crate::test_data::data(),
        Recording(capture.messages).into(),
        Side::YOU,
        Size {
            width: 1728.0,
            height: 1117.0,
        },
    )
    .expect("the capture plays");
    page.still();
    let inspected = "region \"Svyelunite Temple, inspected\"";
    let (hover, opened) = capture.actions.split_at(2);
    page.story_actions(hover).expect("the card is hovered");
    page.find(inspected);
    page.story_actions(opened).expect("the report opens");
    page.find("text \"Drag to select\"");
    page.find(inspected);
}

/// The captured iPad game keeps the description above the keyboard as the host changes
/// its bottom safe inset, and keeps the text when the keyboard closes. A cropped report and
/// a compact phone exercise the same overlay without relying on a generic overlap check,
/// which cannot model a keyboard outside the rendered window.
#[test]
fn report_description_stays_above_keyboard() {
    use game_probe::story::{Body, Story};

    let source = include_str!("../../../game_table/stories/ipad-bug-keyboard.story");
    let Body::Capture { capture, .. } = Story::parse(source).expect("the capture parses").body
    else {
        panic!("the story is a capture");
    };
    for (size, cropped, resting, keyboard) in [
        (
            Size {
                width: 1180.0,
                height: 820.0,
            },
            false,
            25.0,
            422.0,
        ),
        (
            Size {
                width: 1180.0,
                height: 820.0,
            },
            true,
            25.0,
            422.0,
        ),
        (
            Size {
                width: 390.0,
                height: 844.0,
            },
            false,
            34.0,
            340.0,
        ),
    ] {
        let mut page = Page::new(
            crate::test_data::data(),
            Recording(capture.messages.clone()).into(),
            Side::YOU,
            size,
        )
        .expect("the capture plays")
        .with_scale(2.0)
        .with_safe_area(Insets {
            bottom: resting,
            ..Insets::default()
        });
        page.still();
        open(&mut page);
        if cropped {
            mouse(&mut page, PointerPhase::Down, Vec2::new(100.0, 100.0));
            mouse(&mut page, PointerPhase::Move, Vec2::new(300.0, 200.0));
            mouse(&mut page, PointerPhase::Up, Vec2::new(300.0, 200.0));
        } else {
            page.press("button \"Whole window\"");
        }
        page.still();
        let original = page.find(FIELD).rect();
        page.type_text(FIELD, "keyboard report");
        for (index, bottom) in [keyboard, resting].into_iter().enumerate() {
            page.give_input(Input::Device(DeviceInput::Surface {
                size,
                scale: 2.0,
                safe_area: Insets {
                    bottom,
                    ..Insets::default()
                },
            }));
            let field = page.find(FIELD).rect();
            assert!(
                field.y >= 0.0 && field.bottom() <= size.height - bottom,
                "field {field:?}, inset {bottom}"
            );
            assert_eq!(page.field("description").text, "keyboard report");
            let submit = page.find(SUBMIT).rect();
            assert!(
                submit.bottom() <= size.height - bottom,
                "submit {submit:?}, inset {bottom}"
            );
            if cropped && index == 0 {
                page.press(SUBMIT);
                assert!(saves(&mut page).iter().any(|request| matches!(request, Request::SaveBug { description, .. } if description == "keyboard report")));
                break;
            }
        }
        if cropped {
            continue;
        }
        assert_eq!(page.find(FIELD).rect(), original);
        page.press(SUBMIT);
        assert!(saves(&mut page).iter().any(|request| matches!(request, Request::SaveBug { description, .. } if description == "keyboard report")));
    }
}

/// Drags the bug report panel by its title to `to`.
fn drag_report_title(page: &mut Page, to: Vec2) {
    let title = page.find("text \"Report bug\"").rect();
    let grab = Vec2::new(title.x + 16.0, title.y + title.height * 0.5);
    mouse(page, PointerPhase::Down, grab);
    mouse(page, PointerPhase::Move, to);
    mouse(page, PointerPhase::Up, to);
    page.still();
}

/// Dragging the report panel by its non-interactive header moves it within the window bounds,
/// clamps it to the edges, keeps text input and controls working, and resets to the centered
/// default when reopened.
#[test]
fn report_panel_drags_clamps_and_resets_on_reopen() {
    let mut page = sample();
    open(&mut page);
    page.press("button \"Whole window\"");
    page.still();

    let panel_locator = "region \"Report bug\"";
    let initial = page.find(panel_locator).rect();
    let title = page.find("text \"Report bug\"").rect();
    let grab = Vec2::new(title.x + 16.0, title.y + title.height * 0.5);

    // Drag left and up by a known delta.
    let delta = Vec2::new(-280.0, -140.0);
    drag_report_title(&mut page, grab + delta);

    let moved = page.find(panel_locator).rect();
    assert!(
        (moved.x - (initial.x + delta.x)).abs() < 1.0
            && (moved.y - (initial.y + delta.y)).abs() < 1.0,
        "panel should move by {delta:?}: initial={initial:?}, moved={moved:?}"
    );
    let faults: Vec<_> = page
        .faults()
        .into_iter()
        .filter(|fault| matches!(fault.rule, Rule::Overlap | Rule::OnScreen | Rule::Reachable))
        .collect();
    assert!(faults.is_empty(), "moved panel had UI faults: {faults:#?}");

    // Drag past the top-left corner: panel clamps to (0, 0).
    drag_report_title(&mut page, Vec2::new(-500.0, -500.0));
    let top_left = page.find(panel_locator).rect();
    assert!(
        top_left.x.abs() < 1.0 && top_left.y.abs() < 1.0,
        "panel should clamp to top-left: {top_left:?}"
    );

    // Drag past the bottom-right corner: panel clamps inside the window.
    drag_report_title(
        &mut page,
        Vec2::new(SIZE.width + 500.0, SIZE.height + 500.0),
    );
    let bottom_right = page.find(panel_locator).rect();
    assert!(
        (bottom_right.right() - SIZE.width).abs() < 1.0
            && (bottom_right.bottom() - SIZE.height).abs() < 1.0,
        "panel should clamp to bottom-right of {SIZE:?}: {bottom_right:?}"
    );

    // Dragging on the dark backdrop outside the panel does not move it.
    mouse(&mut page, PointerPhase::Down, Vec2::new(40.0, 40.0));
    mouse(&mut page, PointerPhase::Move, Vec2::new(240.0, 240.0));
    mouse(&mut page, PointerPhase::Up, Vec2::new(240.0, 240.0));
    page.still();
    assert_eq!(page.find(panel_locator).rect(), bottom_right);

    // Typing, toggling AI play error?, and submitting still work after moving.
    page.type_text(FIELD, "moved panel report");
    assert_eq!(page.field("description").text, "moved panel report");
    page.press("toggle \"AI play error?\"");
    page.press(SUBMIT);
    assert!(saves(&mut page).iter().any(|request| matches!(
        request,
        Request::SaveBug {
            description,
            ai: true,
            ..
        } if description == "moved panel report"
    )));

    // Closing and reopening starts cleanly at the centered default position.
    page.key(KeyCode::Escape);
    page.still();
    open(&mut page);
    page.press("button \"Whole window\"");
    page.still();
    let reopened = page.find(panel_locator).rect();
    assert!(
        (reopened.x - initial.x).abs() < 1.0 && (reopened.y - initial.y).abs() < 1.0,
        "reopened panel should reset to {initial:?}, got {reopened:?}"
    );
}

/// Compact layouts keep the report bottom sheet fixed when dragged.
#[test]
fn compact_report_sheet_stays_fixed_when_dragged() {
    let compact_size = Size {
        width: 393.0,
        height: 759.0,
    };
    let mut view = ViewBuilder::sample();
    view.script(ScriptBuilder::reset().build());
    let mut compact = Page::new(
        crate::test_data::data(),
        Recording(vec![FixtureMessage::game_update(&view.update())]).into(),
        Side::YOU,
        compact_size,
    )
    .expect("the recording plays");
    compact.still();
    open(&mut compact);
    compact.press("button \"Whole window\"");
    compact.still();

    let panel_locator = "region \"Report bug\"";
    let sheet_before = compact.find(panel_locator).rect();
    let sheet_title = compact.find("text \"Report bug\"").rect();
    let target = Vec2::new(sheet_title.x + 16.0, sheet_title.y - 200.0);
    drag_report_title(&mut compact, target);
    assert_eq!(compact.find(panel_locator).rect(), sheet_before);
}
