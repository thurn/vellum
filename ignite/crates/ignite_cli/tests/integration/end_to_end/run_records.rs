//! CPU records for a supervised command and the managed build it asks Ignite to run.

use std::fs;
use std::path::Path;

use ignite_core::protocol::{Class, Outcome, Usage};
use ignite_store::hub::{open, records};

use super::world::{World, ask, commit, start, ticket};
use crate::fixture;

/// A command our manifest and the run verb can both invoke on Unix and Windows.
fn script(tree: &Path, role: &str) -> String {
    let (path, command, body) = fixture::adapter(role);
    let path = path.replace("adapter", role);
    fs::write(tree.join(path), body).unwrap();
    command.replace("adapter", role)
}

fn assert_same_seconds(recorded: f64, reported: f64) {
    // The values pass through separate SQLite and JSON round trips.
    assert!(
        (recorded - reported).abs() < 1e-9,
        "the hub recorded {recorded} s and the run reported {reported} s"
    );
}

#[test]
fn run_records_its_cpu_and_leaves_a_nested_build_to_its_own_record() {
    let world = World::new("run");
    let daemon = world.daemon("alpha");
    let session = "local_run_records";
    let ticket = ticket(&daemon, "Measure a run and a managed build");
    let tree = start(&daemon, session, &ticket);
    let build = script(&tree, "run-record-build");
    let nested = script(&tree, "run-record-test");
    fs::write(
        tree.join("run-record-home"),
        daemon.options.home.root.to_str().unwrap(),
    )
    .unwrap();
    commit(
        &tree,
        "checks/families.toml",
        &format!(
            "\nneeds = [\"run-record-product\"]\n\n[product.run-record-product]\n\
             build = '{build}'\ninputs = [\"crate:alpha\"]\n\
             outputs = [\"run-record-product\"]\n"
        ),
        "test: require a managed build",
    );
    let hub = open(&world.root.join("hub.db")).unwrap();
    let recorded = || records::of_ticket(&hub, ticket.as_str()).unwrap();
    let run = |command: &str| {
        let mut args = vec!["--class", "batch", "--cores", "1", "--"];
        args.extend(command.split_whitespace());
        let reply = ask(&daemon, session, &tree, "run", &args);
        assert_eq!(reply.exit.code(), 0, "{}", reply.text);
        serde_json::from_value::<Usage>(reply.json.unwrap()["usage"].clone()).unwrap()
    };

    let standalone = run(&build);
    let finished = recorded();
    let runs: Vec<_> = finished.iter().filter(|row| row.verb == "run").collect();
    let [row] = runs.as_slice() else {
        panic!("expected one run record, found {runs:?}");
    };
    assert_eq!(row.class, Class::Batch);
    assert_eq!(row.session.as_ref().unwrap().as_str(), session);
    assert_eq!(
        row.tree.as_ref().unwrap().as_str(),
        tree.file_name().unwrap()
    );
    assert_eq!(row.outcome, Some(Outcome::Pass));
    assert_eq!(
        row.family.as_deref(),
        Some(if cfg!(windows) { "cmd" } else { "sh" })
    );
    assert!(row.cpu_s > 0.0);
    assert_same_seconds(row.cpu_s, standalone.cpu_s);
    assert_same_seconds(row.wall_s, standalone.wall_s);
    assert_same_seconds(row.queued_s, standalone.queued_s);
    assert_eq!(row.peak_mb, standalone.peak_mb);
    fs::remove_file(tree.join("run-record-product")).unwrap();

    let wrapper = run(&nested);
    let finished = recorded();
    let runs: Vec<_> = finished.iter().filter(|row| row.verb == "run").collect();
    let [_, row] = runs.as_slice() else {
        panic!("expected two run records, found {runs:?}");
    };
    let builds: Vec<_> = finished.iter().filter(|row| row.verb == "build").collect();
    let [build] = builds.as_slice() else {
        panic!("expected one managed build record, found {builds:?}");
    };
    assert_eq!(build.family.as_deref(), Some("run-record-product"));
    assert_same_seconds(row.cpu_s, wrapper.cpu_s);
    assert!(row.cpu_s < build.cpu_s, "run: {row:?}, build: {build:?}");
}
