use std::sync::{Arc, Mutex};

use ignite_core::config::LandMode;
use ignite_core::ids::MachineId;
use ignite_core::protocol::client::Exit;

use super::{Container, Fixture, git};
use crate::hubclient::tests::FakeHttpHub;

/// A worker repairs a named failure and retries with one landing command per edit.
#[test]
fn a_cloud_worker_rechecks_a_refused_gate_in_its_next_landing() {
    let mut container = Container::new(
        Fixture::checkout_only(1),
        vec![("unit:a", vec!["a.txt"]), ("lint:b", vec!["b.txt"])],
    );
    container.ctx.machine = MachineId::new("cloud-retry").unwrap();
    container.ctx.config.land.mode = LandMode::Verdict;
    Arc::get_mut(&mut container.landing).unwrap().emergency_db = Some(Arc::new(Mutex::new(
        ignite_store::local::open_in_memory().unwrap(),
    )));
    let hub = FakeHttpHub::start(|method, url, _| {
        assert_eq!((method, url), ("GET", "/cloud/v1/regressions/open"));
        (200, r#"{"regressions":[]}"#.to_owned())
    });
    *container.hub.gate_reader.lock().unwrap() = Some(crate::cloud::tests::cloud_hub_for(
        hub.port,
        "T.1".parse().unwrap(),
    ));
    container.gate.broken_by.lock().unwrap().extend([
        ("unit:a", "a.txt", "broken\n"),
        ("unit:a", "a.txt", "still broken\n"),
    ]);
    let path = &container.lease.path;
    Fixture::edit(path, &[("a.txt", "broken\n")], "break a");

    let refused = container.land();
    assert_eq!(refused.exit, Exit::CheckFailed, "{}", refused.text);
    assert!(refused.text.contains("FAIL     unit:a"), "{}", refused.text);
    assert!(!refused.text.contains("ignite test"), "{}", refused.text);
    let details = refused.json.unwrap();
    let next = details["next"].as_str().unwrap();
    assert!(
        next.contains("commit before running `ignite land`"),
        "{next}"
    );
    assert_eq!(container.gate.passes.lock().unwrap().len(), 1);
    let reads_before_retry = hub.seen.lock().unwrap().len();

    let edited = Fixture::edit(path, &[("a.txt", "still broken\n")], "try a fix");
    let refused = container.land();
    assert_eq!(refused.exit, Exit::CheckFailed, "{}", refused.text);
    assert!(
        refused.text.contains("commit before running"),
        "{}",
        refused.text
    );
    assert_eq!(container.gate.passes.lock().unwrap().len(), 1);
    assert_eq!(
        container.gate.checks_runs.lock().unwrap().last().unwrap().1,
        ["unit:a"]
    );
    assert_eq!(hub.seen.lock().unwrap().len() - reads_before_retry, 2);
    assert!(container.hub.hub.landings().is_empty());
    container.assert_back_on_branch(&edited);

    Fixture::edit(path, &[("a.txt", "fixed\n")], "fix a");
    let landed = container.land();
    assert_eq!(landed.exit, Exit::Success, "{}", landed.text);
    let passes = container.gate.passes.lock().unwrap();
    assert_eq!(passes.len(), 2);
    assert!(!passes[1].iter().any(|check| check == "unit:a"));
    let pushed = container.ctx.git.tip("main").unwrap();
    assert_eq!(
        git(path, &["show", &format!("{pushed}:a.txt")]).trim(),
        "fixed"
    );
}
