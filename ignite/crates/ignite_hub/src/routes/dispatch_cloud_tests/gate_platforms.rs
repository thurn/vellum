//! A ticket whose named files force a digest-gated family into the landing gate goes to any
//! machine whose system the family lists, the cloud included: that machine's own run of the
//! changed checks is all its landing gate needs.

use super::*;

/// The fixture's machines and cloud, with an `interface` family that runs on macOS and Linux,
/// defers Linux, and runs the checks whose allowances in `faults/` or whose settings in
/// `profiles/` change in the landing gate.
fn hub_with_gated_interface() -> Connection {
    let conn = hub_with_cloud();
    let manifest = r#"
[family.rust]
kind = "regression"
adapter = "jsonl"
platforms = "any"
list = "list"
run = "run"
inputs = ["engine/**"]

[family.interface]
kind = "regression"
adapter = "jsonl"
platforms = ["macos", "linux"]
defer_platforms = ["linux"]
digest_changes_run_in_gate = true
list = "list"
run = "run"
inputs = ["client/**", "faults/**", "data/client/profiles/*.json"]
digest_inputs = ["faults/**", "data/client/profiles/*.json"]

[family.interface.digest_gate_inputs]
"**" = ["faults/*.json", "data/client/profiles/*.json"]
"#;
    let manifest =
        Manifest::from_files(&[(PathBuf::from("checks.toml"), manifest.to_owned())]).unwrap();
    super::super::publish_check_families(&conn, &manifest).unwrap();
    conn
}

/// Seen on 2026-12-11: a Commander desktop layout ticket named the desktop profile, and dispatch
/// kept it for a Mac, which was over its build-ticket limit, while the cloud had room.
#[test]
fn a_ticket_naming_a_gated_profile_or_allowance_reaches_the_cloud() {
    for named in [
        "data/client/profiles/desktop.json",
        "faults/1728x1117@2.json",
    ] {
        let mut conn = hub_with_gated_interface();
        set_cloud(&mut conn, true, 2);
        let id = ticket(&mut conn, "client work", &[], named);
        let reply = ask(&mut conn, "m-1", true, start());
        assert_eq!(reply["ticket"], id.as_str(), "{named}: {reply}");
    }
}

#[test]
fn a_portable_orphan_listed_on_a_mac_can_go_to_either_system_or_the_cloud() {
    let mut conn = hub_with_cloud();
    set_cloud(&mut conn, true, 1);
    let linux = json!({"machine": "m-linux", "name": "linux", "os": "linux",
                       "cores": 18, "memory_mb": 65536, "families": ["rust"], "version": "v"});
    assert_eq!(
        post(&mut conn, "/machines/register", &linux, start()).0,
        200
    );
    super::super::switch_on_tests::list_disabled(&mut conn, "rust");
    let owners = crate::upkeep::orphaned_off::restore(&mut conn, at(3.0)).unwrap();
    assert_eq!(owners.len(), 1);
    let owner = &owners[0];
    for (machine, os, time) in [("m-1", "macos", 4.0), ("m-linux", "linux", 5.0)] {
        let mut request = free(machine, &["local_a"]);
        request["os"] = json!(os);
        request["explain"] = json!(true);
        let (status, reply) = post(&mut conn, "/next", &request, at(time));
        assert_eq!(status, 200, "{reply}");
        assert_eq!(reply["ticket"], *owner, "{reply}");
        assert!(hub::fleet::release_reservation(&conn, owner).unwrap());
    }
    let reply = ask(&mut conn, "m-1", true, at(6.0));
    assert_eq!(reply["ticket"], *owner, "{reply}");
    assert_eq!(reply["machine"], "cloud");
}
