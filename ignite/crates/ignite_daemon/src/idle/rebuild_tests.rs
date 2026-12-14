use super::super::rebuild::RebuildCount;
use super::*;

#[test]
fn a_rebuild_counts_the_compiler_units_and_leaves_the_files_as_they_were() {
    let f = Fixture::new();
    let idle = Arc::new(f.idle());
    let before = (f.tree_file("src/core.rs"), f.tree_file("src/other.rs"));
    let verb = RebuildVerb { idle: idle.clone() };
    let reply = verb.run(&f.ctx, &request("rebuild", &["core-body"]));
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(
        reply.text,
        "core-body  45 billion  2 crates  at aaaaaaa\n  core                 33 billion\n  app                  12 billion\n"
    );
    assert_eq!(
        (f.tree_file("src/core.rs"), f.tree_file("src/other.rs")),
        before
    );
    let record = &f.hub.stored_records()[0];
    assert_eq!(record.verb, "rebuild");
    assert_eq!(record.family.as_deref(), Some("core-body"));
    assert_eq!(record.compile_units.len(), 3);
    // The tree's builds match the edit, which no commit holds.
    assert_eq!(f.host.released.lock().unwrap()[0].1, None);

    let stored = verb.run(&f.ctx, &request("rebuild", &["--last"]));
    assert_eq!(stored.text, reply.text);
    let edits = verb.run(&f.ctx, &request("rebuild", &["--list"]));
    assert!(edits.text.starts_with("core-body"), "{}", edits.text);
    let unknown = verb.run(&f.ctx, &request("rebuild", &["nothing"]));
    assert_eq!(unknown.exit, Exit::Usage);
}

#[test]
fn a_rebuild_stopped_midway_restores_the_file_and_measures_the_same_count() {
    let f = Fixture::new();
    let before = f.tree_file("src/core.rs");
    let job = IdleJob::Rebuild {
        name: "core-body".to_owned(),
    };
    f.compiler.stop.store(true, Ordering::SeqCst);
    stopped(&f.idle(), &f.ctx, &job);
    assert_ne!(
        f.tree_file("src/core.rs"),
        before,
        "the stop left the edit applied"
    );

    f.compiler.stop.store(false, Ordering::SeqCst);
    let restarted = f.idle();
    assert_eq!(restarted.next_job(&f.ctx), Some(job.clone()));
    restarted.run(&f.ctx, &job).unwrap();
    assert_eq!(f.tree_file("src/core.rs"), before);
    let counts = restarted.state().counts.clone();
    assert_eq!(counts.len(), 1);
    assert!((counts[0].instructions - 45e9).abs() < 1.0);
}

#[test]
fn a_rebuild_is_measured_again_after_a_hundred_commits() {
    let f = Fixture::new();
    let idle = f.idle();
    let job = IdleJob::Rebuild {
        name: "core-body".to_owned(),
    };
    assert_eq!(idle.next_job(&f.ctx), Some(job.clone()));
    idle.run(&f.ctx, &job).unwrap();
    assert_ne!(idle.next_job(&f.ctx), Some(job.clone()));
    let git = FakeGit::default();
    git.set_tip("master", commit("ddddddd"));
    let ctx = Context {
        git: Arc::new(git),
        ..f.ctx.clone()
    };
    f.host.between.store(99, Ordering::SeqCst);
    assert_ne!(idle.next_job(&ctx), Some(job.clone()));
    f.host.between.store(100, Ordering::SeqCst);
    assert_eq!(idle.next_job(&ctx), Some(job));
}

#[test]
fn a_machine_that_cannot_count_instructions_measures_no_rebuild() {
    let f = Fixture::new();
    let idle = Arc::new(f.idle_on(Os::Windows));
    assert_eq!(
        idle.next_job(&f.ctx)
            .map(|j| matches!(j, IdleJob::Rebuild { .. })),
        Some(false)
    );
    let reply = RebuildVerb { idle: idle.clone() }.run(&f.ctx, &request("rebuild", &["core-body"]));
    assert_eq!(reply.exit, Exit::Usage, "{}", reply.text);
    assert!(
        reply.text.contains("cannot count instructions"),
        "{}",
        reply.text
    );
    assert!(f.hub.stored_records().is_empty());
    assert!(idle.state().counts.is_empty());
}

#[test]
fn units_without_instruction_counts_make_no_rebuild_count() {
    let unit = |instructions| CompileUnit {
        crate_name: "core".to_owned(),
        mode: "build".to_owned(),
        instructions,
        cpu_s: 1.0,
        rebuilt: true,
        hash_changed: None,
    };
    let at = Timestamp::EPOCH;
    let counted = [unit(Some(5.0))];
    assert!(RebuildCount::from_units("e", commit("aaaaaaa"), at, &counted).is_some());
    let mixed = [unit(Some(5.0)), unit(None)];
    assert!(RebuildCount::from_units("e", commit("aaaaaaa"), at, &mixed).is_none());
    assert!(RebuildCount::from_units("e", commit("aaaaaaa"), at, &[]).is_none());
}

#[test]
fn counted_rebuild_uses_the_selected_revision_and_never_enters_the_hardware_series() {
    let f = Fixture::new();
    let verb = RebuildVerb {
        idle: Arc::new(f.idle_on(Os::Linux)),
    };
    let before = f.tree_file("src/core.rs");
    let reply = verb.run(
        &f.ctx,
        &request(
            "rebuild",
            &["--at=bbbbbbb", "core-body", "--count-crates", "core,app"],
        ),
    );
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(reply.text.contains(&"b".repeat(40)));
    assert!(reply.text.contains("Cachegrind"));
    assert!(reply.text.contains("app  12000000000"));
    assert!(reply.text.contains("core  33000000000"));
    assert!(reply.text.contains("total  45000000000"));
    assert_eq!(*f.host.leased.lock().unwrap(), [commit(&"b".repeat(40))]);
    assert_eq!(
        *f.compiler.measured.lock().unwrap(),
        [vec![], vec!["core".to_owned(), "app".to_owned()], vec![]]
    );
    assert_eq!(before, f.tree_file("src/core.rs"));
    assert!(verb.idle.state().counts.is_empty());
    assert!(verb.idle.state().rebuild_tried.is_empty());
    assert!(f.hub.stored_records().is_empty());
    assert_eq!(f.host.released.lock().unwrap().len(), 1);
}

#[test]
fn a_missing_requested_crate_or_one_lost_count_rejects_the_entire_measurement() {
    let f = Fixture::new();
    let verb = RebuildVerb {
        idle: Arc::new(f.idle_on(Os::Linux)),
    };
    let before = f.tree_file("src/core.rs");
    let run = |crates: &str| {
        verb.run(
            &f.ctx,
            &request(
                "rebuild",
                &["core-body", "--count-crates", crates, "--at", "bbbbbbb"],
            ),
        )
    };
    let selected = run("app");
    assert_eq!(selected.exit, Exit::Success);
    assert!(selected.text.contains("total  12000000000"));
    let missing = run("core,missing");
    assert_eq!(missing.exit, Exit::Usage);
    assert!(missing.text.contains("missing"));
    f.compiler.lose_count.store(true, Ordering::SeqCst);
    let partial = run("core,app");
    assert_eq!(partial.exit, Exit::Usage);
    assert!(partial.text.contains("Cachegrind"));
    assert_eq!(before, f.tree_file("src/core.rs"));
    assert_eq!(f.host.released.lock().unwrap().len(), 3);
    assert!(f.hub.stored_records().is_empty());
}

#[test]
fn the_software_counter_is_explicit_and_requires_a_local_commit() {
    let f = Fixture::new();
    let verb = RebuildVerb {
        idle: Arc::new(f.idle_on(Os::Linux)),
    };
    for args in [
        vec!["core-body"],
        vec!["core-body", "--at", "bbbbbbb"],
        vec!["core-body", "--count-crates", "core"],
        vec!["core-body", "--count-crates", "app,", "--at", "bbbbbbb"],
        vec!["core-body", "--count-crates", "app", "--at", "ccccccc"],
        vec![
            "core-body",
            "--count-crates",
            "app",
            "--at",
            "bbbbbbb",
            "--last",
        ],
    ] {
        let reply = verb.run(&f.ctx, &request("rebuild", &args));
        assert_eq!(reply.exit, Exit::Usage, "{args:?}: {}", reply.text);
    }
    assert!(f.host.leased.lock().unwrap().is_empty());
    assert!(f.compiler.measured.lock().unwrap().is_empty());
}

#[test]
fn scoped_rebuild_proves_every_product_and_restores_a_skipped_one() {
    let mut f = Fixture::new();
    f.ctx.config.rebuild[0].products.push("tests".into());
    let verb = RebuildVerb {
        idle: Arc::new(f.idle_on(Os::Linux)),
    };
    let before = f.tree_file("src/core.rs");
    let run = || {
        verb.run(
            &f.ctx,
            &request(
                "rebuild",
                &["core-body", "--count-crates", "core", "--at", "bbbbbbb"],
            ),
        )
    };
    let report = run();
    assert_eq!(report.exit, Exit::Success, "{}", report.text);
    assert!(
        report
            .text
            .contains("product build  33000000000 Ir  2 matched units")
    );
    assert!(
        report
            .text
            .contains("product tests  33000000000 Ir  2 matched units")
    );
    assert_eq!(report.text.matches("unit core  30000000000 Ir").count(), 2);
    assert_eq!(report.text.matches("unit core  3000000000 Ir").count(), 2);
    assert_eq!(report.text.matches("unit core  ").count(), 4);
    assert!(report.text.contains("total  66000000000"));
    *f.compiler.skip_product.lock().unwrap() = Some("tests".into());
    let report = run();
    assert_ne!(report.exit, Exit::Success);
    assert!(report.text.contains("tests skipped"));
    assert!(!report.text.contains("total  "));
    assert_eq!(f.tree_file("src/core.rs"), before);
    let artifacts = f.compiler.artifacts.lock().unwrap();
    assert_eq!(artifacts.len(), 2);
    assert!(artifacts.values().all(|source| *source == before));
    assert!(verb.idle.state().counts.is_empty());
}

#[test]
fn a_restart_during_a_private_edit_restores_all_artifacts_before_releasing_the_tree() {
    let mut f = Fixture::new();
    f.ctx.config.rebuild[0].products.push("tests".into());
    let idle = Arc::new(f.idle_on(Os::Linux));
    let before = f.tree_file("src/core.rs");
    f.compiler.stop.store(true, Ordering::SeqCst);
    let crashed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        RebuildVerb { idle }.run(
            &f.ctx,
            &request(
                "rebuild",
                &["core-body", "--count-crates", "core", "--at", "bbbbbbb"],
            ),
        )
    }));
    assert!(crashed.is_err());
    assert_ne!(f.tree_file("src/core.rs"), before);
    f.compiler.stop.store(false, Ordering::SeqCst);
    let restarted = f.idle_on(Os::Linux);
    restarted.undo_unfinished(&f.ctx).unwrap();
    assert_eq!(f.tree_file("src/core.rs"), before);
    let artifacts = f.compiler.artifacts.lock().unwrap();
    assert_eq!(artifacts.len(), 2);
    assert!(artifacts.values().all(|source| *source == before));
    assert_eq!(f.host.released.lock().unwrap().len(), 1);
    assert!(restarted.state().journal.is_none());
}

#[test]
fn discovery_neither_replaces_nor_hides_an_uncounted_compiler_invocation() {
    use super::super::scoped::totals;
    use crate::wrap::{COUNT_MODE, RUN_MODE};
    let unit = |mode: &str, instructions| CompileUnit {
        crate_name: "core".into(),
        mode: mode.into(),
        instructions,
        cpu_s: 1.0,
        rebuilt: false,
        hash_changed: None,
    };
    let selected = ["core".to_owned()];
    let discovery = unit(RUN_MODE, None);
    let counted = unit(COUNT_MODE, Some(31.0));
    assert!(totals(&selected, std::slice::from_ref(&discovery)).is_err());
    assert!(totals(&selected, &[unit(RUN_MODE, Some(72.0))]).is_err());
    let valid = [
        counted.clone(),
        discovery.clone(),
        counted.clone(),
        unit(RUN_MODE, Some(7.0)),
    ];
    assert_eq!(totals(&selected, &valid).unwrap()["core"], 62);
    for invalid in [
        unit("build", Some(5.0)),
        unit("test", None),
        unit("unknown", Some(9.0)),
        unit(COUNT_MODE, None),
        unit(COUNT_MODE, Some(1.5)),
    ] {
        assert!(totals(&selected, &[counted.clone(), discovery.clone(), invalid]).is_err());
    }
}

#[test]
fn a_scoped_rebuild_waits_for_a_busy_landing_tree_and_gives_up_after_its_limit() {
    let f = Fixture::new();
    let verb = RebuildVerb {
        idle: Arc::new(f.idle_on(Os::Linux)),
    };
    let run = || {
        verb.run(
            &f.ctx,
            &request(
                "rebuild",
                &["core-body", "--count-crates", "core", "--at", "bbbbbbb"],
            ),
        )
    };
    let steps = crate::steps::Steps::new(f.ctx.clock.clone());
    let activity = steps.begin(
        crate::steps::Kind::Verb("rebuild".to_owned()),
        crate::steps::Work::default(),
    );
    let heard = activity.subscribe();
    f.host.busy.store(true, Ordering::SeqCst);
    let report = {
        let _entered = activity.enter();
        run()
    };
    assert_eq!(report.exit, Exit::Conflict, "{}", report.text);
    assert!(report.text.contains("for 60 minutes"), "{}", report.text);
    assert!(f.host.leased.lock().unwrap().is_empty());
    let seen: Vec<String> = heard.try_iter().collect();
    assert!(
        seen.iter()
            .any(|line| line.contains("waiting for a free landing tree (0/60 min)")),
        "expected initial wait step, saw {seen:?}"
    );
    assert!(
        seen.iter()
            .any(|line| line.contains("waiting for a free landing tree (60/60 min)")),
        "expected advancing wait steps so the stall watchdog sees progress, saw {seen:?}"
    );

    let host = f.host.clone();
    let freed = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(20));
        host.busy.store(false, Ordering::SeqCst);
    });
    f.host.busy.store(true, Ordering::SeqCst);
    let report = run();
    freed.join().unwrap();
    assert_eq!(report.exit, Exit::Success, "{}", report.text);
    assert_eq!(f.host.leased.lock().unwrap().len(), 1);
    assert_eq!(f.host.released.lock().unwrap().len(), 1);
}
