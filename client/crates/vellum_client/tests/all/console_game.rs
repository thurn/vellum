//! Tests for `Game` console commands (`decision`, `choose`, `pass`, `delegate`, `concede`,
//! `undo`, `checkpoints`, `rewind`, surgery, `spawn`), object completion including hidden zones,
//! and console recovery driven through `ConsoleService` with `SyncSession`.

use std::ffi::OsString;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

use app_client::command::SessionCommand;
use vellum_client::console::ConsoleService;
use vellum_client::session::Session;
use vellum_client::sync::SyncSession;
use vellum_engine::CardId;
use vellum_protocol::ipc::ChooseRequest;
use vellum_session::protocol::{PlayerView, Status, ZoneName};
use vellum_session::{Game, ReplayFile, SessionId, fault};
use vellum_shell::{Dirs, Profile};

fn temp_dirs(label: &str) -> (PathBuf, Dirs) {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let root = std::env::temp_dir().join(format!(
        "vellum-console-game-{}-{n}-{label}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    let dirs = Dirs::new(&root, root.join("logs"), &Profile::default());
    (root, dirs)
}

fn advance_to_multi_candidate_decision(service: &ConsoleService) -> usize {
    for _ in 0..40 {
        let dec = service.run("decision");
        assert!(dec.ok, "decision failed: {}", dec.to_plain_text());
        let text = dec.to_plain_text();
        let count = text
            .lines()
            .skip(1)
            .filter(|l| l.trim_start().starts_with('['))
            .count();
        if count >= 2 {
            return count;
        }
        let chose = service.run("choose 0");
        assert!(chose.ok, "choose 0 failed: {}", chose.to_plain_text());
    }
    panic!("did not reach a decision with >= 2 candidates");
}

#[test]
fn acceptance_1_deterministic_panic_by_choice() {
    let (root, dirs) = temp_dirs("acc1");
    let replays_dir = dirs.data.join("replays");
    let sync = SyncSession::in_dirs("legacy-jeskai-control", "random", 7, dirs)
        .expect("start sync session");
    let sessions = sync.sessions();
    let service =
        ConsoleService::for_sessions(sessions.clone(), sync.inbox(), Some(replays_dir.clone()));

    // Reach a decision with >= 2 candidates and pick the last one.
    let candidates = advance_to_multi_candidate_decision(&service);
    let before_log_len = sessions.current_replay().expect("replay").log.len();
    let chose = service.run(&format!("choose {}", candidates - 1));
    assert!(chose.ok, "choose last failed: {}", chose.to_plain_text());

    let replay_after = sessions.current_replay().expect("replay");
    let bad_answer = replay_after.log[before_log_len].clone();
    let original_turn = sessions.status().turn.unwrap_or(1);

    // Abandon so the save is flushed to disk, then arm the deterministic panic on `bad_answer`.
    let abandon = service.run("abandon");
    assert!(abandon.ok, "abandon failed: {}", abandon.to_plain_text());
    let saves = sessions.saves();
    assert_eq!(saves.len(), 1);
    let save_path = saves[0].path.clone();
    let original_bytes = std::fs::read(&save_path).expect("read original save");

    // Verify the original save panics on the same thread that will replay the rewind.
    let file = ReplayFile::load(&save_path, &vellum_cards::CARDS).expect("load save");
    service.on_service_thread(move || {
        fault::panic_on_answer(bad_answer);
        let failed_resume = catch_unwind(AssertUnwindSafe(|| {
            Game::from_replay_with_shortcuts(
                &vellum_cards::CARDS,
                &file,
                SessionId(98),
                vellum_client::sync::BUDGET,
                vellum_cards::SHORTCUTS,
            )
        }))
        .err()
        .expect("expected resume to fail on replayed panic");
        assert!(
            failed_resume.downcast_ref::<String>().is_some_and(
                |message| message.contains("a test fault: a panic applying the answer")
            ),
            "expected the armed answer fault"
        );
    });

    // Recover through console commands only: `rewind decision 1`, then choose candidate 0.
    let rewound = service.run("rewind decision 1");
    assert!(
        rewound.ok,
        "rewind decision 1 failed: {}",
        rewound.to_plain_text()
    );

    // The original save must still be preserved on disk beside the rewound save.
    let before_save = save_path.with_file_name(format!(
        "{}.before-1.json",
        save_path.file_stem().unwrap().to_string_lossy()
    ));
    assert!(
        before_save.exists(),
        "expected original save at {}",
        before_save.display()
    );
    assert_eq!(
        std::fs::read(&before_save).expect("read .before-1.json"),
        original_bytes
    );

    // Answer differently (`choose 0`) and play on to the next turn.
    let recovered = service.run("choose 0");
    assert!(
        recovered.ok,
        "choose 0 failed: {}",
        recovered.to_plain_text()
    );
    let mut reached_next_turn = false;
    for _ in 0..80 {
        let turn = sessions.status().turn.unwrap_or(0);
        if turn > original_turn {
            reached_next_turn = true;
            break;
        }
        let step = service.run("choose 0");
        if !step.ok {
            break;
        }
    }
    assert!(
        reached_next_turn,
        "expected game to play on past turn {original_turn}"
    );

    service.close();
    sessions.close();
    let _ = std::fs::remove_dir_all(&root);
}

const CHILD_SAVE: &str = "VELLUM_TEST_OFFLINE_CONSOLE_SAVE";

fn panic_during_battlefield_step(
    sync: &mut SyncSession,
    service: &ConsoleService,
    card_name: &'static str,
) {
    // The initial choice runs on this thread. Recovery and later choices run on the service thread.
    fault::panic_on_battlefield_step(card_name);
    service.on_service_thread(move || fault::panic_on_battlefield_step(card_name));
    let sessions = sync.sessions();
    let panicked = catch_unwind(AssertUnwindSafe(|| {
        for _ in 0..20 {
            let Status::Deciding { decision } = sessions.current().expect("view").view.status
            else {
                break;
            };
            let _ = sync.run(SessionCommand::Choose(ChooseRequest {
                decision: decision.id,
                index: vellum_session::CandidateIndex(0),
                continuation: None,
            }));
        }
    }))
    .err();
    fault::disarm_panic_on_battlefield_step();
    assert!(
        panicked
            .and_then(|panic| panic.downcast::<String>().ok())
            .is_some_and(|message| {
                message.contains(&format!("a test fault: {card_name} is on the battlefield"))
            }),
        "expected step transition with {card_name} on battlefield to panic"
    );
}

#[test]
fn acceptance_2_forced_panic_on_battlefield_step_and_exile_recovery() {
    if let Some(save) = std::env::var_os(CHILD_SAVE) {
        run_offline_status(save);
        return;
    }

    let (root, dirs) = temp_dirs("acc2");
    let replays_dir = dirs.data.join("replays");
    let mut sync = SyncSession::in_dirs("legacy-jeskai-control", "random", 13, dirs)
        .expect("start sync session");
    let sessions = sync.sessions();
    let service = ConsoleService::for_sessions(sessions.clone(), sync.inbox(), Some(replays_dir));
    advance_to_multi_candidate_decision(&service);

    // Spawn a permanent from this game's card table onto the battlefield.
    let card_name = service
        .with_game_or_save(|game| {
            game.table()
                .def(vellum_engine::ids::LargeCardIx::from_index(0))
                .name
        })
        .expect("read card name");
    let spawned = service.run(&format!("spawn \"{card_name}\" battlefield"));
    assert!(spawned.ok, "spawn failed: {}", spawned.to_plain_text());
    panic_during_battlefield_step(&mut sync, &service, card_name);

    let abandon = service.run("abandon");
    assert!(abandon.ok, "abandon failed: {}", abandon.to_plain_text());
    let resumed = service.run("resume");
    assert!(resumed.ok, "resume failed: {}", resumed.to_plain_text());

    let before = sessions.current().expect("resumed game").view;
    let offender = before
        .objects
        .iter()
        .find(|object| {
            object.zone == ZoneName::Battlefield && object.name.as_deref() == Some(card_name)
        })
        .expect("the offending permanent was restored")
        .slot;
    let exiled = service.run(&format!("exile @{}", offender.0));
    assert!(exiled.ok, "exile failed: {}", exiled.to_plain_text());
    let after_exile = sessions.current().expect("game after exile").view;
    assert!(!after_exile.battlefield.contains(&offender));
    assert!(after_exile.objects.iter().any(|object| {
        object.slot == offender
            && object.zone == ZoneName::Exile
            && object.name.as_deref() == Some(card_name)
    }));

    // Cross a step boundary with the fault still armed.
    for _ in 0..10 {
        let step = service.run("choose 0");
        assert!(
            step.ok,
            "choose 0 after exile failed: {}",
            step.to_plain_text()
        );
    }

    let recovered = sessions.current().expect("recovered game").view;
    assert_ne!(
        (recovered.turn.number, recovered.turn.step),
        (before.turn.number, before.turn.step),
        "expected play to advance beyond the step where recovery started"
    );
    let replay = sessions.current_replay().expect("recovered replay");
    assert!(replay.edited, "expected edited flag on recovered replay");
    let answers = replay.human_answer_count();
    let save_path = sessions.status().replay.expect("recovered save path");

    // Flush the save before opening that file in the child.
    let abandon = service.run("abandon");
    assert!(abandon.ok, "abandon failed: {}", abandon.to_plain_text());
    service.close();
    sessions.close();

    assert_offline_status(&save_path, &recovered, answers);
    let _ = std::fs::remove_dir_all(&root);
}

fn run_offline_status(save: OsString) {
    static CATALOG: vellum_cli::Catalog = vellum_cli::Catalog {
        cards: &vellum_cards::CARDS,
        scenarios: vellum_cards::scenarios,
        library_scenarios: || vellum_cards::library::by_card().collect(),
        derived_scenarios: |def| vellum_cards::derive::for_card(def).scenarios,
        fuzz_deck_from: vellum_cards::decks::fuzz_deck_from,
        keystone_family: vellum_cards::decks::keystone_family,
        shortcuts: vellum_cards::SHORTCUTS,
    };
    vellum_cli::console::main(
        &CATALOG,
        &[
            "--save".to_owned(),
            save.into_string().expect("UTF-8 save path"),
            "status".to_owned(),
        ],
    )
    .expect("offline console status");
}

fn assert_offline_status(save_path: &Path, recovered: &PlayerView, answers: usize) {
    let Status::Deciding { decision } = &recovered.status else {
        panic!("expected the recovered game to reach another decision");
    };
    // Quiet mode keeps the test harness from prefixing the console's first line with the test name.
    let output = Command::new(std::env::current_exe().expect("the test binary"))
        .args([
            "--exact",
            "console_game::acceptance_2_forced_panic_on_battlefield_step_and_exile_recovery",
            "--nocapture",
            "--quiet",
        ])
        .env(CHILD_SAVE, save_path)
        .output()
        .expect("start the offline console in a child process");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success() && stdout.contains("1 passed"),
        "the offline console child failed:\n{stdout}\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    for expected in [
        format!("save: {}", save_path.display()),
        format!("game: turn {}, {answers} decisions", recovered.turn.number),
        format!(
            "decision: #{} {:?} ({} candidates)",
            decision.id.seq,
            decision.prompt.purpose,
            decision.candidates.len()
        ),
    ] {
        assert!(
            stdout.lines().any(|line| line == expected),
            "expected {expected:?} in:\n{stdout}"
        );
    }
}

#[test]
fn game_commands_decisions_rewind_surgery_and_completion() {
    let (root, dirs) = temp_dirs("cmds");
    let replays_dir = dirs.data.join("replays");
    let sync = SyncSession::in_dirs("legacy-jeskai-control", "random", 17, dirs)
        .expect("start sync session");
    let sessions = sync.sessions();
    let service =
        ConsoleService::for_sessions(sessions.clone(), sync.inbox(), Some(replays_dir.clone()));

    // `decision`, `delegate`, `undo`, `pass`, `checkpoints`
    let dec = service.run("decision");
    assert!(dec.ok, "decision failed: {}", dec.to_plain_text());
    assert!(dec.to_plain_text().contains("[0]"));

    let delegated = service.run("delegate");
    assert!(
        delegated.ok,
        "delegate failed: {}",
        delegated.to_plain_text()
    );

    let undone = service.run("undo");
    assert!(undone.ok, "undo failed: {}", undone.to_plain_text());

    // Advance to a priority decision where `pass` is available.
    let mut passed = false;
    for _ in 0..20 {
        let reply = service.run("pass");
        if reply.ok {
            passed = true;
            break;
        }
        assert!(service.run("choose 0").ok);
    }
    assert!(passed, "did not reach a priority decision to pass");

    let cps = service.run("checkpoints");
    assert!(cps.ok, "checkpoints failed: {}", cps.to_plain_text());
    assert!(cps.to_plain_text().contains("human decisions:"));

    // Object completion includes hidden zones (e.g. library cards for `exile `).
    let hidden_name = service
        .with_game_or_save(|game| {
            let state = game.state();
            let lib = state.library(vellum_engine::Seat::P0);
            let slot = *lib.last().expect("non-empty library");
            state.definition_name(game.table(), slot).to_owned()
        })
        .expect("read library card");
    let line = format!("exile \"{hidden_name}");
    let completions = service.complete(&line, line.len());
    assert!(
        completions
            .items
            .iter()
            .any(|item| item.text.contains(&hidden_name)),
        "expected hidden library card '{hidden_name}' in completions: {:?}",
        completions.items
    );

    // Surgery commands: `spawn`, `tap`, `untap`, `counters`, `life`, `control`, `bounce`, `destroy`, `move`, `end-turn`
    let card_name = service
        .with_game_or_save(|game| {
            game.table()
                .def(vellum_engine::ids::LargeCardIx::from_index(0))
                .name
        })
        .expect("card name");
    assert!(
        service
            .run(&format!("spawn \"{card_name}\" battlefield"))
            .ok
    );
    assert!(service.run(&format!("tap \"{card_name}\"")).ok);
    assert!(service.run(&format!("untap \"{card_name}\"")).ok);
    assert!(service.run(&format!("counters \"{card_name}\" +1/+1 2")).ok);
    assert!(service.run("life you 15").ok);
    assert!(service.run("life opponent 12").ok);
    assert!(service.run(&format!("control \"{card_name}\" opponent")).ok);
    assert!(service.run(&format!("control \"{card_name}\" you")).ok);
    assert!(service.run(&format!("bounce \"{card_name}\"")).ok);
    assert!(
        service
            .run(&format!("move \"{card_name}\" library --top"))
            .ok
    );
    assert!(service.run("end-turn").ok);

    // Rewind turn 1 with `--reroll --reshuffle`, then `concede`.
    let rewound = service.run("rewind turn 1 --reroll --reshuffle");
    assert!(
        rewound.ok,
        "rewind turn 1 failed: {}",
        rewound.to_plain_text()
    );
    let conceded = service.run("concede");
    assert!(conceded.ok, "concede failed: {}", conceded.to_plain_text());

    service.close();
    sessions.close();
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn acceptance_6_soft_lock_hint_and_choose() {
    use app_client::Input;
    use kit_frame::frame::{Role, Wake};

    let (root, dirs) = temp_dirs("acc6");
    let replays_dir = dirs.data.join("replays");
    let mut sync = SyncSession::in_dirs("legacy-jeskai-control", "random", 7, dirs)
        .expect("start sync session");
    let sessions = sync.sessions();
    let service = ConsoleService::for_sessions(sessions.clone(), sync.inbox(), Some(replays_dir));

    let (mut client, original_id, deadline) = show_recorded_stall(&mut sync);
    let before = client.frame(deadline - 1);
    assert!(
        !game_probe::agent::soft_lock::has_clickable_answer(
            &game_probe::agent::controls::Names::default(),
            before
        ),
        "soft-locked decision should have no clickable answer"
    );
    assert!(
        before
            .resolved
            .iter()
            .all(|el| before.name(el.name) != "failure notice"),
        "hint notice should not appear before 5 seconds"
    );

    let _ = client.frame(deadline);
    assert_eq!(client.wake(), Wake::Now, "the notice needs a new frame");
    let after = client.frame(deadline);
    assert!(
        after
            .resolved
            .iter()
            .any(|el| after.name(el.name) == "Something went wrong. Press ` for the debug console."),
        "the immediate redraw at the deadline should show the hint"
    );
    assert!(
        after
            .resolved
            .iter()
            .any(|el| el.role == Role::Button && after.name(el.name) == "Console"),
        "hint notice should offer Console button"
    );

    // Open the console via backquote and verify `decision` is prefilled as ghost text.
    client.handle(Input::Device(kit_ui::input::Input::Key(
        kit_ui::input::Key {
            code: kit_ui::input::KeyCode::Backquote,
            phase: kit_ui::input::KeyPhase::Down,
            modifiers: kit_ui::input::Modifiers::default(),
        },
    )));
    let _ = client.frame(deadline + 1);
    assert!(client.console_open());
    assert_eq!(client.console_ghost().as_deref(), Some("decision"));

    // Run `choose 0` through the console service and verify the decision completes.
    let chose = service.run("choose 0");
    assert!(chose.ok, "choose 0 failed: {}", chose.to_plain_text());
    let next_id = sessions.status().open_decision.expect("next decision").id;
    assert_eq!(next_id.session, original_id.session);
    assert!(
        next_id.seq > original_id.seq,
        "choose 0 should advance play"
    );

    service.close();
    sessions.close();
    let _ = std::fs::remove_dir_all(&root);
}

fn show_recorded_stall(
    sync: &mut SyncSession,
) -> (
    app_client::Client,
    vellum_session::protocol::DecisionId,
    u64,
) {
    use app_client::driver::Recording;
    use app_client::{Client, Config, Input};
    use kit_frame::frame::Wake;
    use kit_ui::input::{Insets, Size};
    use vellum_protocol::ipc::FixtureMessage;

    const FRAME_NS: u64 = 16_666_667;

    let mut client = Client::new(crate::test_data::data(), Config::LARGEST);
    client.handle(Input::Device(kit_ui::input::Input::Surface {
        size: Size {
            width: 1280.0,
            height: 800.0,
        },
        scale: 2.0,
        safe_area: Insets::default(),
    }));
    for input in sync.take() {
        client.handle(input);
    }
    for tick in 1..=180 {
        client.frame(tick * FRAME_NS);
    }
    assert_eq!(client.screen(), app_screens::screens::Screen::Game);
    assert!(client.settled(), "opening scripts should be settled");
    assert!(game_probe::agent::soft_lock::has_clickable_answer(
        &game_probe::agent::controls::Names::default(),
        client.last_frame()
    ));

    // Replace the settled prompt with a recorded view that offers no answers. The live session
    // still has the real decision. The replacement prompt has no new events or animation.
    let mut update = sync.sessions().current().expect("the open decision's view");
    update.view.events.clear();
    update.view.script = None;
    let Status::Deciding { decision } = &mut update.view.status else {
        panic!("expected an open decision");
    };
    decision.candidates.clear();
    decision.pass_to = None;
    decision.pass_on = None;
    decision.prompt.buttons.clear();
    decision.prompt.marks.clear();
    let original_id = decision.id;
    let recording = Recording(vec![FixtureMessage::game_update(&update)]);
    for view in recording.views().expect("recorded stalled view") {
        client.handle(Input::Update(Box::new(view)));
    }

    let start = 181 * FRAME_NS;
    let deadline = start + 5_000_000_000;
    // Give the prompt a chance to redraw without moving the clock.
    for _ in 0..4 {
        client.frame(start);
        if client.wake() == Wake::At(deadline) {
            return (client, original_id, deadline);
        }
    }
    panic!(
        "expected a wake five seconds after the stall, got {:?}",
        client.wake()
    );
}

/// The generic story checks cannot tell whether a failure left an explanation in scrollback.
/// Exercise the console both before the attack and after the host has assigned a blocker.
#[test]
fn an_ai_warning_explains_itself_after_the_next_decision() {
    use app_client::driver::{Duration, Page, Recording};
    use app_client::{Failure, Input};
    use game_probe::story::{Body, Story};
    use kit_ui::input::{Size, Tier};

    fn read_warning(page: &mut Page) {
        page.press(r#"button "Console""#);
        assert!(page.client().console_open());
        assert_eq!(
            page.client().console_last_line().as_deref(),
            Some("The AI did not answer within 60 seconds.")
        );
        assert_eq!(page.client().console_ghost().as_deref(), Some("abandon"));
        page.run("key Escape");
        assert!(!page.client().console_open());
        assert!(page.try_find(r#"button "Console""#).is_err());
    }

    let attack = include_str!("../../../game_table/stories/human-wait-attack.story");
    let block = include_str!("../../../game_table/stories/human-wait-block.story");
    for (source, before_attack) in [(attack, true), (block, false)] {
        let Body::Capture { capture, .. } = Story::parse(source).unwrap().body else {
            panic!("expected a capture");
        };
        let mut page = Page::new(
            crate::test_data::data(),
            Recording(capture.messages).into(),
            capture.seat,
            Size {
                width: 2560.0,
                height: 1440.0,
            },
        )
        .unwrap()
        .with_scale(capture.scale)
        .with_tier(Tier::Enhanced);
        page.give_input(Input::Failure(Failure::AiSilent));
        if before_attack {
            read_warning(&mut page);
        }
        page.step(Duration(capture.at));
        page.story_actions(&capture.actions).unwrap();
        if before_attack {
            page.find(r#"button "Opponent's Turn""#);
            assert!(page.try_find(r#"button "Console""#).is_err());
        } else {
            page.find(r#"button "1 Blocker""#);
            read_warning(&mut page);
            page.find(r#"button "1 Blocker""#);
        }
    }
}
