//! Tests for the debug console overlay: opening from a focused text field without leaking `` ` ``
//! or `~` into the field, freezing the table, scrollback/history/Ctrl+L, and Tab completion +
//! ghost text + cycling for every registered command.

use app_client::Input;
use app_client::command::Request;
use app_client::driver::{Page, Recording};
use kit_ui::input::Input as DeviceInput;
use kit_ui::input::{Key, KeyCode, KeyPhase, Modifiers, Size, TextChange};
use vellum_console::{Line, Registry, Reply};
use vellum_messages::Msg;
use vellum_protocol::ipc::FixtureMessage;
use vellum_protocol::prompt::Purpose;
use vellum_protocol::protocol::{
    Candidate, CandidateView, DecisionId, DecisionView, Kind, ObjectId, SessionId, Side, StackItem,
    Status, ZoneName,
};
use vellum_protocol::testing::{self, ScriptBuilder, ViewBuilder};

const DESCRIPTION_FIELD: &str = "field \"description\"";

fn window_size() -> Size {
    Size {
        width: 1600.0,
        height: 900.0,
    }
}

fn bug_report_page() -> Page {
    let mut view = ViewBuilder::sample();
    view.script(ScriptBuilder::reset().build());
    let recording = Recording(vec![FixtureMessage::game_update(&view.update())]);
    let mut page = Page::new(
        crate::test_data::data(),
        recording.into(),
        Side::YOU,
        window_size(),
    )
    .unwrap();
    page.still();
    page.chord("Cmd+B");
    page.still();
    page.key(KeyCode::Space);
    page.still();
    page
}

fn insert_text(page: &mut Page, text: &str) {
    page.give_input(Input::Device(DeviceInput::Text(TextChange::Insert(
        text.to_owned(),
    ))));
}

fn press_key(page: &mut Page, code: KeyCode, modifiers: Modifiers) {
    for phase in [KeyPhase::Down, KeyPhase::Up] {
        page.give_input(Input::Device(DeviceInput::Key(Key {
            code,
            phase,
            modifiers,
        })));
    }
}

#[test]
fn backquote_typed_into_focused_text_field_opens_console_without_reaching_field() {
    let mut page = bug_report_page();
    page.type_text(DESCRIPTION_FIELD, "hello");
    assert_eq!(page.field("description").text, "hello");
    assert!(!page.client().console_open());

    // Typing a literal backquote via Text input (e.g. non-US layout or programmatic text).
    insert_text(&mut page, "`");
    assert!(page.client().console_open(), "backquote opens the console");
    assert_eq!(
        page.field("description").text,
        "hello",
        "backquote must not reach the focused description field"
    );
    assert_eq!(page.client().console_buffer(), "");

    // Escape on an empty console closes it and leaves the bug report untouched underneath.
    page.key(KeyCode::Escape);
    assert!(!page.client().console_open());
    assert_eq!(page.field("description").text, "hello");

    // Pressing physical Backquote followed by the OS Text(Insert("`")) event also opens cleanly
    // without leaking into either the field or the console buffer.
    page.key(KeyCode::Backquote);
    insert_text(&mut page, "`");
    assert!(page.client().console_open());
    assert_eq!(page.field("description").text, "hello");
    assert_eq!(page.client().console_buffer(), "");

    // Closing via Backquote on empty line does not leak into the field either.
    page.key(KeyCode::Backquote);
    insert_text(&mut page, "`");
    assert!(!page.client().console_open());
    assert_eq!(page.field("description").text, "hello");

    // Typed tilde (~) also opens the console without reaching the field.
    insert_text(&mut page, "~");
    assert!(page.client().console_open());
    assert_eq!(page.field("description").text, "hello");
}

#[test]
fn console_submit_scrollback_clear_and_history() {
    let mut view = ViewBuilder::sample();
    view.script(ScriptBuilder::reset().build());
    let recording = Recording(vec![FixtureMessage::game_update(&view.update())]);
    let mut page = Page::new(
        crate::test_data::data(),
        recording.into(),
        Side::YOU,
        window_size(),
    )
    .unwrap();
    page.still();
    // Drain startup requests.
    while page.next_request().is_some() {}

    page.key(KeyCode::Backquote);
    assert!(page.client().console_open());
    insert_text(&mut page, "status");
    page.key(KeyCode::Enter);

    let mut requests = Vec::new();
    while let Some(req) = page.next_request() {
        requests.push(req);
    }
    assert!(
        requests.contains(&Request::ConsoleRun("status".to_owned())),
        "submitting a command emits Request::ConsoleRun"
    );
    assert!(
        requests
            .iter()
            .any(|req| matches!(req, Request::ConsoleSaveHistory(text) if text.contains("status"))),
        "submitting a command saves history"
    );

    // Delivering a reply appends to scrollback.
    let before = page.client().console_scrollback_len();
    page.give_input(Input::ConsoleReply(Reply::ok(vec![
        Line::plain("turn 1"),
        Line::plain("screen: game"),
    ])));
    assert_eq!(page.client().console_scrollback_len(), before + 2);

    // Ctrl+L clears scrollback.
    press_key(
        &mut page,
        KeyCode::L,
        Modifiers {
            control: true,
            ..Modifiers::default()
        },
    );
    assert_eq!(page.client().console_scrollback_len(), 0);

    // Up arrow on an empty line recalls the last command from history.
    page.key(KeyCode::ArrowUp);
    assert_eq!(page.client().console_buffer(), "status");
}

#[test]
fn compact_console_completion_updates_native_text() {
    let mut page = completion_test_page();
    page.give_input(Input::Device(DeviceInput::Surface {
        size: Size {
            width: 393.0,
            height: 759.0,
        },
        scale: 3.0,
        safe_area: kit_ui::input::Insets::default(),
    }));
    page.give_input(Input::Device(DeviceInput::OpenConsole));
    assert!(page.client().console_open());

    // Simulate typing through a phone's native text field (TextChange::Replace).
    page.give_input(Input::Device(DeviceInput::Text(TextChange::Replace(
        "st".to_owned(),
    ))));
    assert_eq!(page.client().console_buffer(), "st");

    // Pick the first completion from the live completion strip and verify BeginTextEntry syncs
    // the updated buffer back to the native text field.
    while page.next_request().is_some() {}
    page.press("button \"status\"");
    assert_eq!(page.client().console_buffer(), "status");
    let synced = std::iter::from_fn(|| page.next_request())
        .any(|req| matches!(req, Request::BeginTextEntry { ref text, .. } if text == "status"));
    assert!(
        synced,
        "picking a completion chip should sync the native text field"
    );
}

fn sample_decision() -> DecisionView {
    let make_candidate = |label: &str, option: Candidate| CandidateView {
        label: Msg::literal(label),
        option,
        payments: Vec::new(),
        blocks: Vec::new(),
        nth: None,
        text: None,
        targets: Vec::new(),
    };
    let prompt = testing::prompt(
        Purpose::Priority,
        "Priority",
        Vec::new(),
        testing::one_pick(),
    );
    DecisionView {
        id: DecisionId {
            session: SessionId(1),
            seq: 1,
        },
        kind: Kind::Priority,
        candidates: vec![
            make_candidate("Pass", Candidate::Pass),
            make_candidate(
                "Play Island",
                Candidate::PlayLand {
                    slot: ObjectId(101),
                    face: None,
                },
            ),
        ],
        resolving: None,
        resolving_above: 0,
        prompt: Box::new(prompt),
        pass_to: None,
        pass_on: None,
        source: None,
        halt: false,
        cancellable: false,
        undo: 0,
        undo_depth: 0,
        refused: Vec::new(),
        acting_for: None,
        shortcuts: Vec::new(),
    }
}

fn completion_test_page() -> Page {
    let mut builder = ViewBuilder::sample();
    builder.script(ScriptBuilder::reset().build());
    let mut update = builder.update();

    // Populate battlefield, hand, stack spell, stack trigger, and an open decision with 2
    // candidates so every `ArgKind` (including `Object(Battlefield|Stack|StackTrigger)` and
    // `Candidate`) has real entries in the view.
    let make_obj = |slot: u16, name: &str, zone: ZoneName| {
        let mut obj = update.view.objects[0].clone();
        obj.slot = ObjectId(slot);
        obj.name = Some(name.to_owned());
        obj.zone = zone;
        obj
    };
    let bf1 = make_obj(100, "Grizzly Bears", ZoneName::Battlefield);
    let bf2 = make_obj(101, "Island", ZoneName::Battlefield);
    let spell = make_obj(102, "Lightning Bolt", ZoneName::Stack);
    update.view.objects.push(bf1);
    update.view.objects.push(bf2);
    update.view.objects.push(spell);
    update.view.stack.push(StackItem::Spell {
        slot: ObjectId(102),
        targets: Vec::new(),
        x: Some(0),
        paid: Vec::new(),
        taps_to_pay: None,
        count: 1,
    });
    update.view.stack.push(StackItem::Ability {
        door: None,
        source: Some(ObjectId(100)),
        ability: 0,
        granted: false,
        name: "Grizzly Bears trigger".to_owned(),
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
    update.view.status = Status::Deciding {
        decision: sample_decision(),
    };

    let recording = Recording(vec![FixtureMessage::game_update(&update)]);
    let mut page = Page::new(
        crate::test_data::data(),
        recording.into(),
        Side::YOU,
        window_size(),
    )
    .unwrap();
    page.still();
    page.give_input(Input::Recordings(vec![
        "sample-a".to_owned(),
        "sample-b".to_owned(),
    ]));
    page.give_input(Input::ConsoleSaves(vec![
        "game-1".to_owned(),
        "game-2".to_owned(),
    ]));
    page
}

/// Acceptance item 7: for every registered command, Tab on an empty argument offers at least one
/// completion, the ghost text is the first one, and a repeated Tab cycles through them.
#[test]
fn every_registered_command_completes_shows_ghost_text_and_cycles_on_tab() {
    let mut page = completion_test_page();
    page.key(KeyCode::Backquote);
    assert!(page.client().console_open());

    let registry = Registry::<()>::with_defaults(true);
    let ctrl = Modifiers {
        control: true,
        ..Modifiers::default()
    };

    for spec in registry.specs() {
        if spec.args.is_empty() {
            continue;
        }
        // Clear line before testing this command.
        press_key(&mut page, KeyCode::C, ctrl);
        assert_eq!(page.client().console_buffer(), "");

        insert_text(&mut page, &format!("{} ", spec.name));
        let ghost = page.client().console_ghost();
        assert!(
            ghost.as_deref().is_some_and(|g| !g.is_empty()),
            "command `{}` should show non-empty ghost text on empty first argument",
            spec.name
        );

        page.key(KeyCode::Tab);
        let items = page.client().console_completion_items();
        let ghost_str = ghost.as_deref().unwrap();
        if items.is_empty() {
            // A unique completion is accepted directly into the buffer by `LineEditor` without
            // leaving a multi-item menu open.
            let expected = format!("{} {}", spec.name, ghost_str);
            assert!(
                page.client().console_buffer().starts_with(&expected),
                "command `{}` single completion should insert `{}` (got `{}`)",
                spec.name,
                expected,
                page.client().console_buffer()
            );
        } else {
            assert_eq!(
                ghost.as_deref(),
                Some(items[0].as_str()),
                "command `{}` ghost text should equal its first completion",
                spec.name
            );
            if items.len() >= 2 {
                let first_sel = page.client().console_completion_selected();
                page.key(KeyCode::Tab);
                let second_sel = page.client().console_completion_selected();
                assert_ne!(
                    first_sel, second_sel,
                    "command `{}` repeated Tab should cycle completions (items: {:?})",
                    spec.name, items
                );
            }
        }
    }
}

#[test]
fn ui_reset_drops_held_card_and_closes_open_sheet() {
    use app_client::driver::Action;
    use kit_frame::frame::StateBits;
    use vellum_card_records::{TokenMakers, fixture_message};
    use vellum_protocol::prompt::Marked;
    use vellum_protocol::script::{Mark, Subject};

    let Input::Update(mut update) =
        super::flat_layer::deciding(super::flat_layer::prompt("Pay {1}{U}"))
    else {
        unreachable!("deciding supplies an update");
    };
    let slot = update
        .view
        .objects
        .iter()
        .position(|object| object.name.as_deref() == Some("Counterspell"))
        .expect("sample has Counterspell");
    if let Status::Deciding { decision } = &mut update.view.status {
        decision.prompt.marks = vec![Marked {
            on: Subject::Object {
                slot: ObjectId(u16::try_from(slot).unwrap()),
            },
            mark: Mark::Eligible,
        }];
    }
    let msg = FixtureMessage::game_update(&update);
    let cards = fixture_message(std::slice::from_ref(&msg), TokenMakers::NONE);

    let recording = Recording(vec![cards, msg]);
    let mut page = Page::new(
        crate::test_data::data(),
        recording.into(),
        Side::YOU,
        window_size(),
    )
    .unwrap();
    page.still();

    let size = window_size();
    page.act(&Action::Hold(
        "card \"Counterspell\"".into(),
        format!("{},{}", size.width / 2.0, size.height / 2.0),
    ));
    assert!(
        page.find("card \"Counterspell\"")
            .state
            .has(StateBits::HELD),
        "Counterspell should be held before ui reset"
    );

    page.chord("Cmd+B");
    page.still();
    assert!(
        page.client().sheet_open(),
        "bug report sheet should be open before ui reset"
    );

    page.give_input(Input::UiReset);
    page.still();

    assert!(
        !page.client().sheet_open(),
        "ui reset must close any open sheet"
    );
    assert!(
        !page.client().console_open(),
        "ui reset must leave the console closed"
    );
    assert!(
        !page
            .find("card \"Counterspell\"")
            .state
            .has(StateBits::HELD),
        "ui reset must drop any held card"
    );
}

/// Tab on a prefix that several commands share puts the first in the line and lists all of them
/// on the desktop with the current one marked, a second Tab moves the mark, a prefix with one
/// match completes with no list, and typing closes the list.
#[test]
fn tab_lists_every_candidate_and_marks_the_current_one() {
    let mut page = completion_test_page();
    page.key(KeyCode::Backquote);
    assert!(page.client().console_open());

    insert_text(&mut page, "tr");
    page.key(KeyCode::Tab);
    let items = page.client().console_completion_items();
    assert!(
        items.len() > 1,
        "`tr` should match several commands: {items:?}"
    );
    assert!(items.iter().all(|item| item.starts_with("tr")), "{items:?}");
    assert_eq!(page.client().console_completion_selected(), Some(0));
    assert_eq!(page.client().console_buffer(), items[0]);
    // The list is drawn: one button per candidate, each findable by its name.
    for item in &items {
        page.find(&format!("button \"{item}\""));
    }

    page.key(KeyCode::Tab);
    assert_eq!(page.client().console_completion_selected(), Some(1));
    assert_eq!(page.client().console_buffer(), items[1]);

    // Typing closes the list.
    insert_text(&mut page, "x");
    assert!(page.client().console_completion_items().is_empty());

    // A prefix with a single match completes without a list.
    press_key(
        &mut page,
        KeyCode::C,
        Modifiers {
            control: true,
            ..Modifiers::default()
        },
    );
    insert_text(&mut page, "triggers");
    press_key(
        &mut page,
        KeyCode::U,
        Modifiers {
            control: true,
            ..Modifiers::default()
        },
    );
    insert_text(&mut page, "trigg");
    page.key(KeyCode::Tab);
    assert_eq!(page.client().console_buffer(), "triggers");
    assert!(page.client().console_completion_items().is_empty());
}
