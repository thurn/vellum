use super::*;

#[test]
fn a_command_in_a_code_span_or_at_a_line_start_is_named() {
    let named = |text: &str| named_in(text).map(HubCommand::text);
    assert_eq!(
        named("Read `ignite ledger --hours 24` and the fleet view."),
        Some("ignite ledger".to_owned())
    );
    assert_eq!(
        named("Then run:\n\n    ignite fleet cloud on\n"),
        Some("ignite fleet".to_owned())
    );
}

/// A ticket used to need a fleet machine when its text named a ticket command that the cloud
/// refused, so card tickets avoided naming them and cloud slots sat idle.
#[test]
fn prose_and_ticket_commands_name_none() {
    for text in [
        "The ledger and the fleet view show where the time went.",
        "Comment with `ignite ticket comment TX1 x`, then `ignite close -m done`.",
        "Run `ignite check` and `ignite land`; read `ignite ticket show TX1`.",
        "`ignite release --needs fleet` when stuck.",
        "Run `ignite ticket list --label bug-report --all --json` or `ignite list`.",
        "Unlink with `ignite ticket dep remove T1 T2`, then `ignite ticket close T2 -m done`.",
        "Set `ignite ticket update T1 --add-label tier:high` in one `ignite ticket batch`.",
        "Attach with `ignite ticket attach T1 report.tar.gz`; run `ignite plan check E`.",
        "Not `ignite` alone, nor `ledger`.",
    ] {
        assert_eq!(named_in(text), None, "{text}");
    }
}

#[test]
fn the_executable_refuses_the_fleets_commands_only() {
    let refused = |args: &[&str]| refused(args).map(HubCommand::text);
    assert_eq!(
        refused(&["--json", "ledger", "--hours", "5"]),
        Some("ignite ledger".to_owned())
    );
    assert_eq!(
        refused(&["fleet", "cloud", "on"]),
        Some("ignite fleet".to_owned())
    );
    assert_eq!(refused(&["ticket", "close", "TX1"]), None);
    assert_eq!(refused(&["ticket", "list"]), None);
    assert_eq!(refused(&["close", "-m", "done"]), None);
}
