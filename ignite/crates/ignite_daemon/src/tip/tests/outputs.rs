//! Failure output belongs to the machine that produced it.
use super::*;

fn scratch_file(text: &str) -> PathBuf {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let path = ignite_core::test_files::temp_dir()
        .join(format!("ignite-tip-output-{}-{n}.txt", std::process::id()));
    std::fs::write(&path, text).unwrap();
    path
}

#[test]
fn a_failure_quotes_the_output_file_this_machine_wrote() {
    let world = World::new();
    let ctx = world.ctx("m-1");
    let tip = commit("cccc000");
    world.land(&tip);
    world.work.set_checks(&tip, vec![check("a", 'a')]);
    world.work.set_outcome(&tip, &name("unit:a"), Outcome::Fail);
    let file = scratch_file("first line\nlast line\n");
    world
        .work
        .set_output(&name("unit:a"), file.to_str().unwrap());

    world.verifier().verify(&ctx, &tip).unwrap();

    assert_eq!(world.hub.regressions()[0].output, "first line\nlast line");
    let _ = std::fs::remove_file(file);
}

#[test]
fn an_empty_output_file_is_replaced_by_its_path() {
    let world = World::new();
    let ctx = world.ctx("m-1");
    let tip = commit("cccc000");
    world.land(&tip);
    world.work.set_checks(&tip, vec![check("a", 'a')]);
    world.work.set_outcome(&tip, &name("unit:a"), Outcome::Fail);
    let file = scratch_file("");
    world
        .work
        .set_output(&name("unit:a"), file.to_str().unwrap());

    world.verifier().verify(&ctx, &tip).unwrap();

    assert_eq!(
        world.hub.regressions()[0].output,
        file.display().to_string()
    );
    let _ = std::fs::remove_file(file);
}

#[test]
fn an_output_path_in_a_cached_result_is_printed_and_not_opened() {
    let world = World::new();
    let ctx = world.ctx("m-1");
    let tip = commit("cccc000");
    world.land(&tip);
    let failing = check("a", 'a');
    world.work.set_checks(&tip, vec![failing.clone()]);
    // A cached failure names a path. On the machine that reads it, that path can be any file.
    let private = scratch_file("contents of a file on this machine");
    world
        .hub
        .store(&[NewResult {
            key: failing.key.clone(),
            outcome: Outcome::Fail,
            machine: MachineId::new("m-1").unwrap(),
            record: RecordId(1),
            output: Some(private.display().to_string()),
            tail: None,
            cost: ignite_core::protocol::hub::ResultCost::default(),
            areas: Vec::new(),
            stage: None,
        }])
        .unwrap();

    // The failure was already run again here once, so it stands.
    let mut verifier = world.verifier();
    verifier.rechecked.insert(failing.key.clone());
    verifier.verify(&ctx, &tip).unwrap();

    assert_eq!(
        world.hub.regressions()[0].output,
        private.display().to_string()
    );
    let _ = std::fs::remove_file(private);
}
