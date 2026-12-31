//! A diagnostic on a line the change wrote refuses the landing without building `staging`.

use ignite_core::protocol::client::{Exit, Reply};

use super::super::repo::edits;
use super::{World, in_verdict_mode, world};

/// Lands a change to `a.txt` whose check `unit:a`, of the build family `unit`, reports a
/// warning on `line` of it, showing `source` there.
fn land_with_warning(line: u32, source: &str) -> (World, Reply) {
    let world = in_verdict_mode(world());
    world.gate.builds.lock().unwrap().push("unit");
    let change = [("a.txt", "mine\n  let x = 1;")];
    // The fake repository holds only object IDs, so give it the text of the change's blob.
    for blob in edits(&change).into_values() {
        let mut texts = world.git.texts.lock().unwrap();
        texts.insert(blob, change[0].1.to_owned());
    }
    world.hold("tree-01", "t.1", "local_a", &change);
    world
        .gate
        .failing
        .lock()
        .unwrap()
        .insert("unit:a".to_owned());
    *world.gate.diagnostic.lock().unwrap() = Some(format!(
        "warning: unused variable: `x`\n --> a.txt:{line}:7\n  |\n{line} | {source}\n  |   ^"
    ));
    let reply = world.land_as("tree-01", "local_a");
    (world, reply)
}

#[test]
fn a_lint_on_a_line_the_change_wrote_is_refused_without_building_staging() {
    let (world, reply) = land_with_warning(2, "  let x = 1;");

    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert!(
        reply.text.contains("a.txt:2, a line this change wrote"),
        "{}",
        reply.text
    );
    assert!(world.gate.checks_runs.lock().unwrap().is_empty());
}

#[test]
fn a_lint_elsewhere_is_still_compared_with_staging() {
    // The file holds no such line, as for a diagnostic in a file the change did not write.
    let (world, reply) = land_with_warning(9, "fn elsewhere() {}");

    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert!(!world.gate.checks_runs.lock().unwrap().is_empty());
}
