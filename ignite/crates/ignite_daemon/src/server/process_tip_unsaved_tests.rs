use super::*;

/// On 2026-12-26 a tip round's process died while the disk was full. The daemon ended the round
/// `incomplete` but could not save that, so the tip loop waited on the finished round again.
#[test]
fn a_new_turn_skips_a_finished_round_whose_ending_could_not_be_saved() {
    let machine = TipMachine::new("unsaved-tip-round");
    machine.threads.hang_first.store(true, Ordering::SeqCst);
    let ctx = machine.threads.ctx.clone();
    let tip = machine.git.tip("staging").unwrap();
    let (server, tips) = machine.daemon();
    machine.switch.set(Some(server.clone()));
    let waiting = turn_on_a_thread(tips, ctx.clone());
    assert!(until(|| lock(&machine.hung.lock).is_some()));
    let (dead, _) = server.running_internal(ROUND_VERB).unwrap();
    let state = || {
        handle_store::get(&lock(&machine.db), dead.as_str())
            .unwrap()
            .unwrap()
            .state
    };

    lock(&machine.db)
        .execute_batch(
            "CREATE TEMP TRIGGER refuse BEFORE INSERT ON main.handles
             WHEN NEW.state != 'running' BEGIN SELECT RAISE(ABORT, 'disk full'); END;",
        )
        .unwrap();
    // The process releases its lock, which is how it dies here.
    drop(lock(&machine.hung.lock).take());
    let (mut tips, turn) = waiting.join().unwrap();
    let error = turn.unwrap_err().to_string();
    assert!(error.contains("cannot be run again safely"), "{error}");
    assert_eq!(state(), "running");
    assert!(server.running_internal(ROUND_VERB).is_none());

    let checking = std::thread::spawn(move || tips.turn(&ctx, 0));
    assert!(until(|| machine.commands.begun() == 1));
    let (next, _) = server.running_internal(ROUND_VERB).unwrap();
    assert_ne!(next, dead);
    lock(&machine.db)
        .execute_batch("DROP TRIGGER refuse;")
        .unwrap();
    server.handles().save_unsaved().unwrap();
    assert_eq!(state(), "incomplete");
    machine.commands.finish_all();
    assert_eq!(
        checking.join().unwrap().unwrap(),
        Some((tip, TipOutcome::Verified))
    );
    assert_eq!(machine.threads.started.load(Ordering::SeqCst), 2);
}
