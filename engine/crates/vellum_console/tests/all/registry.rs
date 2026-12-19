//! Registry tests: all commands registered, tools tier gating, stub runners, and `help`.

use vellum_console::{ParsedArg, Registry, Reply, Tier, parse_line};

const PLAYER_COMMANDS: &[&str] = &[
    // Diagnostics
    "history",
    "status",
    "decision",
    "log",
    "threads",
    "version",
    "help",
    // Game state
    "board",
    "zone",
    "object",
    "stack",
    "pending",
    "effects",
    "triggers",
    "events",
    "replay",
    "find",
    "check",
    "diff",
    "why",
    // Decisions
    "choose",
    "pass",
    "delegate",
    "concede",
    "undo",
    // Time travel
    "checkpoints",
    "rewind decision",
    "rewind turn",
    // Surgery
    "move",
    "exile",
    "destroy",
    "bounce",
    "remove",
    "skip-trigger",
    "life",
    "counters",
    "tap",
    "untap",
    "control",
    "spawn",
    "end-turn",
    // Session and process
    "saves",
    "resume",
    "abandon",
    "restart",
    "reload",
    "safe-mode",
    "background list",
    "background auto",
    "background",
    "version use",
    "settings reset",
    "cache clear",
    "report",
    "save export",
    // Client
    "ui reset",
    "update check",
    "tree",
    "png",
    "do",
];

const TOOLS_COMMANDS: &[&str] = &["fixture", "playground"];

#[test]
fn all_design_commands_are_registered() {
    let player_reg = Registry::<()>::with_defaults(false);
    for &name in PLAYER_COMMANDS {
        assert!(
            player_reg.get(name).is_some(),
            "missing player command '{name}'"
        );
    }
    for &name in TOOLS_COMMANDS {
        assert!(
            player_reg.get(name).is_none(),
            "tools command '{name}' should not register in non-tools build"
        );
    }

    let tools_reg = Registry::<()>::with_defaults(true);
    for &name in PLAYER_COMMANDS.iter().chain(TOOLS_COMMANDS.iter()) {
        assert!(
            tools_reg.get(name).is_some(),
            "missing command '{name}' in tools registry"
        );
    }
    for &name in TOOLS_COMMANDS {
        assert_eq!(tools_reg.get(name).unwrap().tier, Tier::Tools);
    }
}

#[test]
fn stub_runners_answer_not_implemented() {
    let reg = Registry::<()>::with_defaults(true);
    let reply = reg.run_line("status", None, &mut ());
    assert_eq!(reply, Reply::not_implemented());
    assert!(!reply.ok);
    assert_eq!(reply.to_plain_text(), "error: not implemented");
}

#[test]
fn recovery_commands_explain_when_the_host_is_unavailable() {
    let registry = Registry::<()>::with_defaults(false);
    for name in ["restart", "reload"] {
        let reply = registry.run_line(name, None, &mut ());
        assert!(!reply.ok);
        assert!(reply.to_plain_text().contains("unavailable"));
        let help = registry.run_line(&format!("help {name}"), None, &mut ());
        assert!(help.to_plain_text().contains("desktop"));
    }
}

#[test]
fn help_is_generated_from_specs() {
    let reg = Registry::<()>::with_defaults(true);

    let all = reg.run_line("help", None, &mut ());
    assert!(all.ok);
    let text = all.to_plain_text();
    assert!(text.contains("exile"));
    assert!(text.contains("rewind decision"));
    assert!(text.contains("playground"));

    let one = reg.run_line("help rewind", None, &mut ());
    assert!(one.ok);
    let one_text = one.to_plain_text();
    assert!(one_text.contains("rewind decision"));
    assert!(one_text.contains("rewind turn"));
    assert!(one_text.contains("--reroll"));
    assert!(one_text.contains("--reshuffle"));

    let unknown = reg.run_line("help nonexistent", None, &mut ());
    assert!(!unknown.ok);
}

#[test]
fn custom_runner_can_be_installed() {
    let mut reg = Registry::<u32>::with_defaults(false);
    assert!(reg.set_runner("pass", |_reg, _cmd, count| {
        *count += 1;
        Reply::ok_text(format!("passed {count}"))
    }));
    let mut counter = 0u32;
    let reply = reg.run_line("pass; pass", None, &mut counter);
    assert!(reply.ok);
    assert_eq!(counter, 2);
    assert_eq!(reply.to_plain_text(), "passed 1\npassed 2");
}

/// `background list` and `background auto` are their own commands, and any other word after
/// `background` is the name of the background to show, which the client checks.
#[test]
fn background_subcommands_and_names_parse_apart() {
    let reg = Registry::<()>::with_defaults(false);
    let list = parse_line(&reg, "background list", None).expect("parses");
    assert_eq!((list[0].name, list[0].args.len()), ("background list", 0));
    let auto = parse_line(&reg, "background auto", None).expect("parses");
    assert_eq!((auto[0].name, auto[0].args.len()), ("background auto", 0));
    let named = parse_line(&reg, "background observatory", None).expect("parses");
    assert_eq!(named[0].name, "background");
    assert_eq!(
        named[0].args,
        vec![ParsedArg::Text("observatory".to_owned())]
    );
    assert!(parse_line(&reg, "background", None).is_err());
}
