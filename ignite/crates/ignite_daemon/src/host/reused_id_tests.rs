//! A verb run again in a new process under the same handle counts its `host-run` and
//! `host-build` calls from 1 again, so its request IDs repeat those of the process that died.

use super::*;

#[test]
fn a_reused_request_id_for_another_command_starts_that_command() {
    let db = database();
    let runs = runs_folder("reused-id");
    let handle = running(&db, "L-7");
    let first = daemon(&db, &runs, None);
    let listing = run_call(&handle, 11, T0);
    let old = until_started(|| send(&first.registry, &listing));
    drop(first);

    // The landing's process died and the landing runs again in a new process, whose eleventh
    // call is a different command: it must not be handed the first process's run.
    let second = daemon(&db, &runs, None);
    assert!(send(&second.registry, &hello(&handle)).unwrap().running);
    let mut other = run_call(&handle, 11, T0);
    other.spec.args = vec!["uv".to_owned(), "list".to_owned(), "counts".to_owned()];
    let new = until_started(|| send(&second.registry, &other));
    assert_ne!(new, old);
    assert_eq!(second.starter.begun(), 1);
    // Repeating the new call finds the new run.
    assert_eq!(started(send(&second.registry, &other).unwrap()), new);
    assert_eq!(second.starter.begun(), 1);
    let _ = fs::remove_dir_all(&runs);
}

#[test]
fn a_reused_request_id_for_another_build_runs_that_build() {
    let db = database();
    let runs = runs_folder("reused-build-id");
    let handle = running(&db, "L-8");
    let daemon = daemon(&db, &runs, None);
    let tree = TreeId::new("landing-1").unwrap();
    for product in ["rust-tests", "python-env"] {
        daemon.builds.script(&tree, product, BuildResult::Current);
    }
    let answered = |call: &Build| loop {
        match send(&daemon.registry, call).unwrap() {
            BuildReply::Waiting { .. } => {}
            reply => break reply,
        }
    };
    let first = Build {
        handle: handle.clone(),
        request_id: RequestId::new(handle.clone(), 26),
        first_asked_at: T0,
        tree: tree.clone(),
        product: "rust-tests".to_owned(),
        packages: vec![],
        next_packages: vec![],
        next_program: None,
        test_targets: ignite_core::inputs::TestTargets::new(),
        count_crates: None,
        who: BuildWho {
            class: Class::Land,
            ticket: None,
            session: None,
            retry_failure: false,
            reserve: None,
            sweep_cores: None,
        },
    };
    assert_eq!(answered(&first), BuildReply::Current);
    // The landing runs again in a new process, whose twenty-sixth call orders another build.
    let other = Build {
        product: "python-env".to_owned(),
        ..first.clone()
    };
    assert_eq!(answered(&other), BuildReply::Current);
    assert_eq!(daemon.builds.requests().len(), 2);
    // Repeating that call joins its build.
    assert_eq!(answered(&other), BuildReply::Current);
    assert_eq!(daemon.builds.requests().len(), 2);
    // A refused request never reaches the build manager, which alone remembers failed builds.
    let foreign = Build {
        request_id: RequestId::new(running(&db, "L-9"), 1),
        ..other
    };
    assert!(send(&daemon.registry, &foreign).is_err());
    assert_eq!(daemon.builds.requests().len(), 2);
    let _ = fs::remove_dir_all(&runs);
}
