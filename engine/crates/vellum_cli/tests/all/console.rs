use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use vellum_cards::decks::{named, owned};
use vellum_cards::{CARDS, SHORTCUTS};
use vellum_cli::console::run_save;
use vellum_engine::Seat;
use vellum_session::protocol::{Candidate, DecisionView, Status, ZoneName};
use vellum_session::{
    CandidateIndex, Game, PlayerView, ReplayFile, SessionId, StartGame, StopsSetting,
};

use crate::common::TEST;

fn temp_dir(label: &str) -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "vellum-cli-console-{}-{n}-{label}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn to_human(game: &mut Game) -> PlayerView {
    let mut last = None;
    while let Some(view) = game.next_view() {
        last = Some(view);
    }
    last.expect("the game plays on")
}

fn deciding(view: &PlayerView) -> Option<&DecisionView> {
    match &view.status {
        Status::Deciding { decision } => Some(decision),
        _ => None,
    }
}

/// Plays a short game until at least one permanent is on the battlefield and at least two human
/// decisions have been recorded, returning the replay and one battlefield object's slot number.
fn record_sample_game() -> (ReplayFile, u16) {
    let start = StartGame {
        format: vellum_session::Format::constructed(),
        seed: 7,
        decks: [0, 1]
            .map(|_| owned(named("legacy-jeskai-control").unwrap().list))
            .into(),
        humans: vec![Seat::P0],
        agents: StartGame::others(2, &[Seat::P0], "greedy"),
        stops: StopsSetting::SMART,
        sideboards: Vec::new(),
        ante: false,
        supplements: Vec::new(),
    };
    let mut game = Game::new(&CARDS, &start, SessionId(1)).unwrap();
    let mut view = to_human(&mut game);
    for _ in 0..30 {
        let on_battlefield = view
            .objects
            .iter()
            .find(|obj| obj.zone == ZoneName::Battlefield)
            .map(|obj| obj.slot.0);
        if let Some(slot) = on_battlefield
            && game.replay().human_answer_count() >= 2
        {
            return (game.replay().clone(), slot);
        }
        let Some(d) = deciding(&view) else { break };
        let pick = d
            .candidates
            .iter()
            .position(|c| matches!(c.option, Candidate::PlayLand { .. }))
            .or_else(|| {
                d.candidates
                    .iter()
                    .position(|c| matches!(c.option, Candidate::Pass))
            })
            .unwrap_or(0);
        let index = CandidateIndex(u16::try_from(pick).unwrap());
        game.choose(game.answer(d.id, index).unwrap());
        view = to_human(&mut game);
    }
    panic!("did not reach a state with a battlefield permanent and >= 2 human answers");
}

#[test]
fn offline_save_status_exile_and_rewind_leave_original_untouched() {
    let dir = temp_dir("save");
    let save_path = dir.join("game.json");
    let (replay, battlefield_slot) = record_sample_game();
    let original_answers = replay.human_answer_count();
    replay.save(&save_path).expect("write initial save");
    let original_bytes = std::fs::read(&save_path).expect("read original bytes");

    // `status` succeeds without writing an edited save.
    let status = run_save(&TEST, &save_path, "status").expect("status succeeds");
    assert!(
        status.reply.ok,
        "status failed: {}",
        status.reply.to_plain_text()
    );
    assert!(status.reply.to_plain_text().contains("turn "));
    assert!(status.saved.is_none());
    assert_eq!(std::fs::read(&save_path).unwrap(), original_bytes);

    // `exile` writes an edited save beside the original, leaves the original untouched, and
    // replays to its end with the permanent in exile.
    let exile =
        run_save(&TEST, &save_path, &format!("exile @{battlefield_slot}")).expect("exile succeeds");
    assert!(
        exile.reply.ok,
        "exile failed: {}",
        exile.reply.to_plain_text()
    );
    let exiled_path = exile.saved.expect("exile writes edited save");
    assert_eq!(exiled_path.parent(), save_path.parent());
    assert_ne!(exiled_path, save_path);
    assert_eq!(std::fs::read(&save_path).unwrap(), original_bytes);
    let exiled_bytes = std::fs::read(&exiled_path).unwrap();

    let exiled_replay = ReplayFile::load(&exiled_path, &CARDS).expect("load exiled replay");
    let (_, exiled_view) =
        Game::replay_exactly_with_shortcuts(&CARDS, &exiled_replay, SessionId(2), SHORTCUTS)
            .expect("exiled replay replays to end");
    let exiled_obj = exiled_view
        .objects
        .iter()
        .find(|obj| obj.slot.0 == battlefield_slot)
        .expect("exiled object present in view");
    assert_eq!(exiled_obj.zone, ZoneName::Exile);

    // `rewind decision 1` writes another edited save beside the original, leaves the original
    // untouched, and replays to its end with one fewer human answer.
    let rewind = run_save(&TEST, &save_path, "rewind decision 1").expect("rewind succeeds");
    assert!(
        rewind.reply.ok,
        "rewind failed: {}",
        rewind.reply.to_plain_text()
    );
    let rewound_path = rewind.saved.expect("rewind writes edited save");
    assert_eq!(rewound_path.parent(), save_path.parent());
    assert_ne!(rewound_path, save_path);
    assert_ne!(rewound_path, exiled_path);
    assert_eq!(std::fs::read(&save_path).unwrap(), original_bytes);
    assert_eq!(std::fs::read(&exiled_path).unwrap(), exiled_bytes);

    let rewound_replay = ReplayFile::load(&rewound_path, &CARDS).expect("load rewound replay");
    assert_eq!(rewound_replay.human_answer_count(), original_answers - 1);
    Game::replay_exactly_with_shortcuts(&CARDS, &rewound_replay, SessionId(3), SHORTCUTS)
        .expect("rewound replay replays to end");

    let _ = std::fs::remove_dir_all(&dir);
}
