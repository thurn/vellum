//! Tests for `Game` console commands (`decision`, `choose`, `pass`, `delegate`, `concede`,
//! `undo`, `checkpoints`, `rewind`, surgery, `spawn`), object completion including hidden zones,
//! and console recovery driven through `ConsoleService` with `SyncSession`.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use app_client::command::SessionCommand;
use vellum_client::console::ConsoleService;
use vellum_client::session::Session;
use vellum_client::sync::SyncSession;
use vellum_engine::CardId;
use vellum_protocol::ipc::ChooseRequest;
use vellum_session::protocol::Status;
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

struct DisarmFaults;
impl Drop for DisarmFaults {
    fn drop(&mut self) {
        fault::disarm_panic_on_answer();
        fault::disarm_panic_on_battlefield_step();
    }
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
    let _disarm = DisarmFaults;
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

    fault::panic_on_answer(bad_answer);

    // Resuming the save panics again as it replays `bad_answer`.
    let file = ReplayFile::load(&save_path, &vellum_cards::CARDS).expect("load save");
    let failed_resume = catch_unwind(AssertUnwindSafe(|| {
        Game::from_replay_with_combos(
            &vellum_cards::CARDS,
            &file,
            SessionId(98),
            vellum_client::sync::BUDGET,
            vellum_cards::COMBOS,
        )
    }));
    assert!(
        failed_resume.is_err(),
        "expected resume to fail on replayed panic"
    );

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

#[test]
fn acceptance_2_forced_panic_on_battlefield_step_and_exile_recovery() {
    let _disarm = DisarmFaults;
    let (root, dirs) = temp_dirs("acc2");
    let replays_dir = dirs.data.join("replays");
    let mut sync = SyncSession::in_dirs("legacy-jeskai-control", "random", 13, dirs)
        .expect("start sync session");
    let sessions = sync.sessions();
    let service =
        ConsoleService::for_sessions(sessions.clone(), sync.inbox(), Some(replays_dir.clone()));

    // Keep opening hand (`choose 0` if mulligan) until we are in a priority decision on turn 1+.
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

    // Arm the fault: panic whenever `card_name` is on the battlefield at the start of a step.
    fault::panic_on_battlefield_step(card_name);

    // Trigger a step transition through `SyncSession`, which panics on the armed fault.
    let current_id = match sessions.current().expect("current view").view.status {
        Status::Deciding { decision } => decision.id,
        other => panic!("expected Deciding, got {other:?}"),
    };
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
    }));
    let _ = current_id;
    assert!(
        panicked.is_err(),
        "expected step transition with {card_name} on battlefield to panic"
    );

    // Recover: `abandon` (if needed), `resume`, `exile <object>`, then play on.
    let _ = service.run("abandon");
    let resumed = service.run("resume");
    assert!(resumed.ok, "resume failed: {}", resumed.to_plain_text());

    let exiled = service.run(&format!("exile \"{card_name}\""));
    assert!(exiled.ok, "exile failed: {}", exiled.to_plain_text());

    // Play on for several decisions without panicking!
    for _ in 0..10 {
        let dec = service.run("decision");
        assert!(dec.ok);
        if dec.to_plain_text().contains("no open decision") {
            break;
        }
        let step = service.run("choose 0");
        assert!(
            step.ok,
            "choose 0 after exile failed: {}",
            step.to_plain_text()
        );
    }

    // Flush the save and verify it replays to its end in a fresh `Game::from_replay_with_combos`.
    let abandon = service.run("abandon");
    assert!(abandon.ok);
    let saves = sessions.saves();
    assert!(!saves.is_empty());
    let save_path = saves[0].path.clone();
    service.close();
    sessions.close();

    fault::disarm_panic_on_battlefield_step();
    let file = ReplayFile::load(&save_path, &vellum_cards::CARDS).expect("load edited replay");
    assert!(file.edited, "expected edited flag on saved replay");
    let (mut replayed_game, _view) = Game::from_replay_with_combos(
        &vellum_cards::CARDS,
        &file,
        SessionId(99),
        vellum_client::sync::BUDGET,
        vellum_cards::COMBOS,
    )
    .expect("edited save must replay cleanly");
    assert!(matches!(
        replayed_game.view().status,
        Status::Deciding { .. }
    ));

    let _ = std::fs::remove_dir_all(&root);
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
    use app_client::{Client, Config, Input};
    use kit_frame::frame::{Role, Wake};
    use kit_ui::input::{Insets, Size};

    let (root, dirs) = temp_dirs("acc6");
    let replays_dir = dirs.data.join("replays");
    let mut sync = SyncSession::in_dirs("legacy-jeskai-control", "random", 7, dirs)
        .expect("start sync session");
    let sessions = sync.sessions();
    let service = ConsoleService::for_sessions(sessions.clone(), sync.inbox(), Some(replays_dir));

    let mut client = Client::new(crate::test_data::data(), Config::LARGEST);
    client.handle(Input::Device(kit_ui::input::Input::Surface {
        size: Size {
            width: 1280.0,
            height: 800.0,
        },
        scale: 2.0,
        safe_area: Insets::default(),
    }));

    // Deliver the session's initial inputs to the client, then strip clickable answers from the
    // open human decision to simulate a UI soft-lock while keeping the session's real decision id.
    let mut initial_update = None;
    for input in sync.take() {
        if let Input::Update(update) = &input {
            initial_update = Some(update.clone());
        }
        client.handle(input);
    }
    let mut stuck_update = initial_update.expect("initial update");
    let original_id = match &mut stuck_update.view.status {
        Status::Deciding { decision } => {
            decision.candidates.clear();
            decision.pass_to = None;
            decision.pass_on = None;
            decision.prompt.buttons.clear();
            decision.prompt.marks.clear();
            decision.id
        }
        other => panic!("expected Deciding status, got {other:?}"),
    };
    client.handle(Input::Update(stuck_update));

    // Settle the opening scripts, then advance past 5 seconds without clicking anything.
    let mut now = 0_u64;
    for _ in 0..180 {
        now += 16_666_667;
        let _ = client.frame(now);
    }
    let Wake::At(deadline) = client.wake() else {
        panic!("the stalled decision should schedule a wake without further input");
    };
    assert!((now + 1..=now + 5_000_000_000).contains(&deadline));
    assert_eq!(client.screen(), app_screens::screens::Screen::Game);
    assert!(client.settled(), "opening scripts should be settled");
    let before = client.frame(deadline - 1);
    assert!(
        !game_probe::agent::soft_lock::has_clickable_answer(before),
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
    let after = client.frame(deadline + 1);
    assert!(
        after
            .resolved
            .iter()
            .any(|el| after.name(el.name) == "Something went wrong. Press ` for the debug console."),
        "soft-lock hint notice should appear within 5 seconds"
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
    let _ = client.frame(deadline + 2);
    assert!(client.console_open());
    assert_eq!(client.console_ghost().as_deref(), Some("decision"));

    // Run `choose 0` through the console service and verify the decision completes.
    let chose = service.run("choose 0");
    assert!(chose.ok, "choose 0 failed: {}", chose.to_plain_text());
    assert_ne!(
        sessions.status().open_decision.as_ref().map(|d| d.id),
        Some(original_id),
        "choose 0 should complete the pending decision"
    );

    service.close();
    sessions.close();
    let _ = std::fs::remove_dir_all(&root);
}
