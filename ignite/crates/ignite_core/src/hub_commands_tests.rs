use super::*;

#[test]
fn a_command_in_a_code_span_or_at_a_line_start_is_named() {
    let named = |text: &str| named_in(text, false, false, None).map(HubCommand::text);
    assert_eq!(
        named("Read `ignite ledger --hours 24` and the fleet view."),
        Some("ignite ledger".to_owned())
    );
    assert_eq!(
        named("Then run:\n\n    ignite ticket close TX1 -m done\n"),
        Some("ignite ticket close".to_owned())
    );
    assert_eq!(
        named("Link them with `ignite ticket dep TX1 TX2`."),
        Some("ignite ticket dep".to_owned())
    );
    assert_eq!(
        named("Set `ignite ticket update TX1 --notes x` on each child."),
        Some("ignite ticket update".to_owned())
    );
    assert_eq!(
        named("Attach the bundle with `ignite ticket attach TX1 report.tar.gz`."),
        Some("ignite ticket attach".to_owned())
    );
}

#[test]
fn prose_and_cloud_commands_name_none() {
    for text in [
        "The ledger and the fleet view show where the time went.",
        "Comment with `ignite ticket comment TX1 x`, then `ignite close -m done`.",
        "Run `ignite check` and `ignite land`; read `ignite ticket show TX1`.",
        "`ignite release --needs fleet` when stuck.",
        "List with `ignite ticket list --ancestor E1` or `ignite list --ancestor=E1 --json`.",
        "Link with `ignite ticket dep add T1 T2` or `ignite ticket dep add T1 T2 --kind blocks`.",
        "Not `ignite` alone, nor `ledger`.",
    ] {
        assert_eq!(named_in(text, false, false, None), None, "{text}");
    }
}

#[test]
fn attach_own_allows_ticket_attach_without_granting_coordinator_commands() {
    let attach = "Upload with `ignite ticket attach TX1 report.tar.gz --no-comment`.";
    assert_eq!(
        named_in(attach, false, false, None).map(HubCommand::text),
        Some("ignite ticket attach".to_owned())
    );
    assert_eq!(named_in(attach, false, true, None), None);
    assert_eq!(named_in(attach, true, false, None), None);
    assert_eq!(
        named_in("Use `ignite ticket batch`.", false, true, None).map(HubCommand::text),
        Some("ignite ticket batch".to_owned())
    );
    let parent: TicketId = "E".parse().unwrap();
    assert_eq!(
        named_in("Run `ignite plan check E`.", false, true, Some(&parent)).map(HubCommand::text),
        Some("ignite plan check".to_owned())
    );
}

#[test]
fn refused_list_and_dep_forms_are_still_named() {
    let named = |text: &str| named_in(text, false, false, None).map(HubCommand::text);
    for (text, expected) in [
        ("Run `ignite ticket list`.", "ignite ticket list"),
        ("Run `ignite list --all`.", "ignite list"),
        (
            "Run `ignite ticket list --ancestor E1 --all`.",
            "ignite ticket list",
        ),
        ("Run `ignite ticket dep remove T1 T2`.", "ignite ticket dep"),
        ("Run `ignite ticket dep list T1`.", "ignite ticket dep"),
        (
            "Run `ignite ticket dep add T1 T2 --external`.",
            "ignite ticket dep",
        ),
        (
            "Run `ignite ticket dep add T1 T2 --kind related`.",
            "ignite ticket dep",
        ),
    ] {
        assert_eq!(named(text), Some(expected.to_owned()), "{text}");
    }
}

#[test]
fn only_whole_refusals_are_refused_by_the_executable() {
    let refused = |args: &[&str]| refused_whole(args).map(HubCommand::text);
    assert_eq!(
        refused(&["--json", "ledger", "--hours", "5"]),
        Some("ignite ledger".to_owned())
    );
    assert_eq!(
        refused(&["ticket", "close", "TX1"]),
        Some("ignite ticket close".to_owned())
    );
    assert_eq!(
        refused(&["fleet", "cloud", "on"]),
        Some("ignite fleet".to_owned())
    );
    assert_eq!(
        refused(&["ticket", "list"]),
        Some("ignite ticket list".to_owned())
    );
    assert_eq!(
        refused(&["ticket", "dep", "remove", "T1", "T2"]),
        Some("ignite ticket dep".to_owned())
    );
    assert_eq!(
        refused(&["ticket", "dep", "add", "T1", "T2", "--external"]),
        Some("ignite ticket dep".to_owned())
    );
    assert_eq!(
        refused(&["ticket", "dep", "add", "T1", "T2", "--kind=related"]),
        Some("ignite ticket dep".to_owned())
    );
    // The session may update its own ticket's notes, file tickets in a batch, list descendants
    // with --ancestor and add plain blocks dependencies.
    assert_eq!(
        refused(&["ticket", "update", "TX1", "--estimate", "30"]),
        None
    );
    assert_eq!(refused(&["ticket", "batch"]), None);
    assert_eq!(refused(&["ticket", "attach", "TX1", "report.tar.gz"]), None);
    assert_eq!(refused(&["ticket", "show", "TX1"]), None);
    assert_eq!(refused(&["ticket", "list", "--ancestor", "E1"]), None);
    assert_eq!(refused(&["ticket", "dep", "add", "T1", "T2"]), None);
    assert_eq!(
        refused(&["ticket", "dep", "add", "T1", "T2", "--kind", "blocks"]),
        None
    );
    assert_eq!(refused(&["close", "-m", "done"]), None);
}
