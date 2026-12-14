//! Wired console command runners for `status`, `threads`, `version`, `log`, `abandon`,
//! `saves`, and `resume`.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::time::Duration;

use vellum_console::{Line, ParsedArg, ParsedCommand, Registry, Reply, Span, TokenClass};
use vellum_session::{AbandonOutcome, SaveInfo, journal, list_saves};

use super::ConsoleContext;

/// Default number of journal entries shown by `log` when no count is given.
const DEFAULT_LOG_LINES: usize = 20;

/// Installs the command runners implemented by the console service.
pub(super) fn register(registry: &mut Registry<ConsoleContext>) {
    registry.set_runner("status", status);
    registry.set_runner("threads", threads);
    registry.set_runner("version", version);
    registry.set_runner("log", log);
    registry.set_runner("abandon", abandon);
    registry.set_runner("saves", saves);
    registry.set_runner("resume", resume);
    registry.set_runner("exit-recovery", exit_recovery);
    vellum_session::console::register_game_commands(registry);
    super::inspect::register(registry);
}

fn kv_line(key: &str, value_class: TokenClass, value: impl Into<String>) -> Line {
    Line::from_spans(vec![
        Span::new(TokenClass::Keyword, format!("{key}: ")),
        Span::new(value_class, value),
    ])
}

fn format_age(age: Duration) -> String {
    let ms = age.as_millis();
    if ms < 1_000 {
        format!("{ms}ms")
    } else if ms < 60_000 {
        format!("{:.1}s", age.as_secs_f64())
    } else {
        format!("{}m {}s", age.as_secs() / 60, age.as_secs() % 60)
    }
}

fn build_version_string() -> String {
    let pkg = env!("CARGO_PKG_VERSION");
    let commit = env!("VELLUM_COMMIT");
    let short: String = commit.chars().take(12).collect();
    if cfg!(feature = "tools") {
        format!("{pkg} ({short}, tools)")
    } else {
        format!("{pkg} ({short})")
    }
}

fn status(
    _registry: &Registry<ConsoleContext>,
    _cmd: &ParsedCommand,
    ctx: &mut ConsoleContext,
) -> Reply {
    let client = ctx.client_status();
    let session_status = ctx.sessions().map(|sessions| sessions.status());
    let mut lines = Vec::new();
    lines.push(kv_line(
        "screen",
        TokenClass::Plain,
        if client.screen.is_empty() {
            "unknown".to_owned()
        } else {
            client.screen
        },
    ));
    if let Some(status) = session_status {
        let game_text = match status.session {
            Some(id) => {
                let save = status
                    .replay
                    .as_deref()
                    .and_then(|p| p.file_stem())
                    .and_then(|s| s.to_str())
                    .unwrap_or("unsaved");
                let turn = status
                    .turn
                    .map_or_else(|| "?".to_owned(), |t| t.to_string());
                format!(
                    "#{} ({save}, turn {turn}, {} decisions)",
                    id.0, status.decisions
                )
            }
            None => "none".to_owned(),
        };
        lines.push(kv_line("game", TokenClass::Plain, game_text));

        let age_text = status.last_answer_age.map_or_else(
            || "no answers yet".to_owned(),
            |age| format!("last answer {} ago", format_age(age)),
        );
        let leaked_text = if status.leaked_threads > 0 {
            format!(", leaked: {}", status.leaked_threads)
        } else {
            String::new()
        };
        lines.push(kv_line(
            "thread",
            if status.leaked_threads > 0 {
                TokenClass::Error
            } else {
                TokenClass::Plain
            },
            format!("{} ({age_text}{leaked_text})", status.thread_state),
        ));

        let decision_text = match status.open_decision {
            Some(open) => format!(
                "#{} {:?} ({} candidates)",
                open.id.seq, open.kind, open.candidates
            ),
            None => "none".to_owned(),
        };
        lines.push(kv_line("decision", TokenClass::Plain, decision_text));

        let (panic_class, panic_text) = match status.last_panic {
            Some(msg) => (TokenClass::Error, msg),
            None => (TokenClass::Plain, "none".to_owned()),
        };
        lines.push(kv_line("last panic", panic_class, panic_text));
    } else {
        lines.push(kv_line("game", TokenClass::Plain, "none (no session)"));
        lines.push(kv_line("thread", TokenClass::Plain, "idle"));
        lines.push(kv_line("decision", TokenClass::Plain, "none"));
        lines.push(kv_line("last panic", TokenClass::Plain, "none"));
    }
    let (recovery_class, recovery_text) = match client.recovery_reason {
        Some(reason) => (TokenClass::Error, reason),
        None => (TokenClass::Plain, "none".to_owned()),
    };
    lines.push(kv_line("recovery", recovery_class, recovery_text));
    lines.push(kv_line(
        "version",
        TokenClass::String,
        build_version_string(),
    ));
    Reply::ok(lines)
}

fn threads(
    _registry: &Registry<ConsoleContext>,
    _cmd: &ParsedCommand,
    ctx: &mut ConsoleContext,
) -> Reply {
    let running = vellum_host::registry::running();
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for name in running {
        *counts.entry(name).or_insert(0) += 1;
    }
    let mut lines = Vec::new();
    if counts.is_empty() {
        lines.push(Line::plain("no registered threads running"));
    } else {
        for (name, count) in counts {
            lines.push(Line::from_spans(vec![
                Span::new(TokenClass::Keyword, name),
                Span::plain(format!(" ({count})")),
            ]));
        }
    }
    if let Some(status) = ctx.sessions().map(|sessions| sessions.status())
        && status.leaked_threads > 0
    {
        lines.push(Line::error(format!(
            "leaked game threads: {}",
            status.leaked_threads
        )));
    }
    Reply::ok(lines)
}

fn version(
    _registry: &Registry<ConsoleContext>,
    _cmd: &ParsedCommand,
    _ctx: &mut ConsoleContext,
) -> Reply {
    Reply::ok(vec![
        kv_line("version", TokenClass::String, env!("CARGO_PKG_VERSION")),
        kv_line("commit", TokenClass::String, env!("VELLUM_COMMIT")),
        kv_line(
            "build",
            TokenClass::Keyword,
            if cfg!(feature = "tools") {
                "tools"
            } else {
                "player"
            },
        ),
    ])
}

fn log(
    _registry: &Registry<ConsoleContext>,
    cmd: &ParsedCommand,
    _ctx: &mut ConsoleContext,
) -> Reply {
    let count = match cmd.args.first() {
        Some(ParsedArg::Int(n)) => usize::try_from(*n).unwrap_or(DEFAULT_LOG_LINES),
        _ => DEFAULT_LOG_LINES,
    };
    let records = journal::recent_nowait(count);
    if records.is_empty() {
        return Reply::ok_text("no journal entries");
    }
    let lines = records
        .into_iter()
        .map(|record| {
            let level_class = match record.level {
                journal::Level::Error | journal::Level::Warn => TokenClass::Error,
                journal::Level::Info => TokenClass::Keyword,
                journal::Level::Debug => TokenClass::Ghost,
            };
            Line::from_spans(vec![
                Span::new(TokenClass::Ghost, format!("{} ", record.time)),
                Span::new(level_class, format!("[{:?}] ", record.level)),
                Span::new(TokenClass::Keyword, format!("{}: ", record.source)),
                Span::plain(record.message),
            ])
        })
        .collect();
    Reply::ok(lines)
}

fn abandon(
    _registry: &Registry<ConsoleContext>,
    _cmd: &ParsedCommand,
    ctx: &mut ConsoleContext,
) -> Reply {
    let Some(sessions) = ctx.sessions() else {
        return Reply::err("no session is attached");
    };
    match sessions.abandon(ctx.abandon_timeout()) {
        AbandonOutcome::NoGame => Reply::err("no game in progress"),
        AbandonOutcome::Stopped { session } => Reply::ok(vec![Line::from_spans(vec![
            Span::plain(format!(
                "abandoned game #{}; game thread stopped. Run ",
                session.0
            )),
            Span::new(TokenClass::Verb, "resume"),
            Span::plain(" to reload from the last saved decision."),
        ])]),
        AbandonOutcome::Leaked {
            session,
            leaked_threads,
        } => Reply::ok(vec![
            Line::error(format!(
                "abandoned game #{}; game thread did not stop in time and was detached (leaked: {leaked_threads}).",
                session.0
            )),
            Line::from_spans(vec![
                Span::plain("Run "),
                Span::new(TokenClass::Verb, "resume"),
                Span::plain(" to continue or "),
                Span::new(TokenClass::Verb, "restart"),
                Span::plain(" to clean up."),
            ]),
        ]),
    }
}

fn saves(
    _registry: &Registry<ConsoleContext>,
    _cmd: &ParsedCommand,
    ctx: &mut ConsoleContext,
) -> Reply {
    let list: Vec<SaveInfo> = if let Some(sessions) = ctx.sessions() {
        sessions.saves()
    } else if let Some(dir) = ctx.replays_dir() {
        list_saves(dir)
    } else {
        Vec::new()
    };
    if list.is_empty() {
        return Reply::ok_text("no saved games");
    }
    let lines = list
        .into_iter()
        .map(|info| {
            let turn = info.turn.map_or_else(|| "?".to_owned(), |t| t.to_string());
            let decisions = info
                .decisions
                .map_or_else(|| "?".to_owned(), |d| d.to_string());
            let gens = info
                .generations
                .iter()
                .map(|g| g.index.to_string())
                .collect::<Vec<_>>()
                .join(",");
            let mut spans = vec![
                Span::new(TokenClass::String, info.name),
                Span::plain(format!("  turn {turn}  decisions {decisions}")),
            ];
            if info.edited {
                spans.push(Span::new(TokenClass::Flag, "  edited"));
            }
            spans.push(Span::new(TokenClass::Ghost, format!("  gens:[{gens}]")));
            Line::from_spans(spans)
        })
        .collect();
    Reply::ok(lines)
}

fn resume(
    _registry: &Registry<ConsoleContext>,
    cmd: &ParsedCommand,
    ctx: &mut ConsoleContext,
) -> Reply {
    let Some(sessions) = ctx.sessions() else {
        return Reply::err("no session is attached");
    };
    let named = match cmd.args.first() {
        Some(ParsedArg::Save(name) | ParsedArg::Text(name)) => Some(name.as_str()),
        _ => None,
    };
    if let Some(save) = named {
        match sessions.resume_save(save) {
            Ok(resumed) => {
                ctx.clear_recovery();
                ctx.send_current_cards();
                let id = resumed.session.map_or(0, |s| s.0);
                let mut msg = format!("resumed '{save}' as game #{id}");
                if resumed.moved_aside > 0 {
                    let _ = write!(
                        msg,
                        " (moved {} unreadable generation(s) aside)",
                        resumed.moved_aside
                    );
                }
                Reply::ok_text(msg)
            }
            Err(err) => Reply::err(format!("could not resume '{save}': {err}")),
        }
    } else {
        let resumed = sessions.resume_latest();
        if let Some(session) = resumed.session {
            ctx.clear_recovery();
            ctx.send_current_cards();
            let mut msg = format!("resumed latest saved game as game #{}", session.0);
            if resumed.moved_aside > 0 {
                let _ = write!(
                    msg,
                    " (moved {} unreadable save(s) aside)",
                    resumed.moved_aside
                );
            }
            Reply::ok_text(msg)
        } else {
            Reply::err("no unfinished saved game to resume")
        }
    }
}

fn exit_recovery(
    _registry: &Registry<ConsoleContext>,
    _cmd: &ParsedCommand,
    ctx: &mut ConsoleContext,
) -> Reply {
    ctx.clear_recovery();
    ctx.send_input(app_client::Input::LeaveRecovery);
    Reply::ok_text("left recovery mode")
}
