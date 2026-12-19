//! Session and process commands run on the console service thread.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::time::Duration;

use kit_base::table_scene::{TABLE_SCENES, TableScene};
use vellum_console::{Line, ParsedArg, ParsedCommand, Registry, Reply, Span, TokenClass};
use vellum_session::{AbandonOutcome, SaveInfo, journal, list_saves};

use super::ConsoleContext;

/// Default number of journal entries shown by `log` when no count is given.
const DEFAULT_LOG_LINES: usize = 20;

/// Installs the command runners implemented by the console service.
pub(super) fn register(registry: &mut Registry<ConsoleContext>) {
    registry.set_runner("history", history);
    registry.set_runner("status", status);
    registry.set_runner("threads", threads);
    registry.set_runner("version", version);
    registry.set_runner("log", log);
    registry.set_runner("abandon", abandon);
    registry.set_runner("reload", recover);
    registry.set_runner("restart", recover);
    registry.set_runner("saves", saves);
    registry.set_runner("resume", resume);
    registry.set_runner("exit-recovery", exit_recovery);
    registry.set_runner("safe-mode", safe_mode);
    registry.set_runner("background list", background_list);
    registry.set_runner("background auto", background_auto);
    registry.set_runner("background", background);
    registry.set_runner("version use", version_use);
    registry.set_runner("settings reset", settings_reset);
    registry.set_runner("cache clear", cache_clear);
    registry.set_runner("report", report);
    registry.set_runner("save export", save_export);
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

fn history(
    _registry: &Registry<ConsoleContext>,
    _cmd: &ParsedCommand,
    ctx: &mut ConsoleContext,
) -> Reply {
    let mut history = vellum_console::History::default();
    if let Some(dir) = ctx.replays_dir().and_then(std::path::Path::parent)
        && let Err(error) = history.load_file(&dir.join(vellum_console::HISTORY_FILE_NAME))
    {
        return Reply::err(error.to_string());
    }
    Reply::ok(
        history
            .entries()
            .iter()
            .enumerate()
            .map(|(i, entry)| {
                Line::from_spans(vec![
                    Span::new(TokenClass::Number, format!("{:>4}  ", i + 1)),
                    Span::plain(entry.as_str()),
                ])
            })
            .collect(),
    )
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

fn recover(
    _registry: &Registry<ConsoleContext>,
    cmd: &ParsedCommand,
    ctx: &mut ConsoleContext,
) -> Reply {
    use app_client::command::Request;
    use vellum_update::{RecoveryMarker, RecoveryReason};

    let interface = ctx.frame_host().unwrap_or(0);
    // Hosts before 2.9 cannot pass a recovery reason. Some 2.10 hosts predate the
    // relaunch monitor, so only ask the process to quit when the host advertises it.
    let request = match cmd.name {
        "reload" if interface >= 0x0002_0009 => {
            Request::Reload(Some(RecoveryReason::Asked.as_str()))
        }
        #[cfg(any(target_os = "macos", windows, target_os = "linux"))]
        "restart" if interface >= 0x0002_000b => Request::Quit,
        _ => return vellum_console::commands::unsupported_host(cmd),
    };
    let Some(dir) = ctx.data_dir() else {
        return vellum_console::commands::unsupported_host(cmd);
    };
    let marker = RecoveryMarker::new(RecoveryReason::Asked, cmd.name, env!("VELLUM_COMMIT"));
    if let Err(error) = marker.write(dir) {
        return Reply::err(format!("{}: {error}", cmd.name));
    }
    #[cfg(any(target_os = "macos", windows, target_os = "linux"))]
    if request == Request::Quit
        && let Err(error) = crate::recovery::ask_monitor_to_relaunch()
    {
        return Reply::err(format!("restart: {error}"));
    }
    ctx.send_platform_request(request);
    Reply::ok(Vec::new())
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
    if ctx.joined() {
        return Reply::err(super::game_host::JOINED);
    }
    let named = match cmd.args.first() {
        Some(ParsedArg::Save(name) | ParsedArg::Text(name)) => Some(name.as_str()),
        _ => None,
    };
    // The newest game is a hosted room's: it resumes with its room open, so that its guests
    // can reconnect, and never as a single-player game. Only the session thread opens a
    // room, so the client is asked to send it `SessionCommand::ResumeRoom`.
    if named.is_none()
        && ctx
            .data_dir()
            .is_some_and(crate::multiplayer::newest_is_hosted)
    {
        ctx.clear_recovery();
        ctx.send_input(app_client::Input::ResumeRoom);
        return Reply::ok_text("resuming the hosted game with its room open");
    }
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

fn safe_mode(
    _registry: &Registry<ConsoleContext>,
    cmd: &ParsedCommand,
    ctx: &mut ConsoleContext,
) -> Reply {
    let enabled = match cmd.args.first() {
        Some(ParsedArg::Keyword(kw)) if kw == "on" => true,
        Some(ParsedArg::Keyword(kw)) if kw == "off" => false,
        _ => return Reply::err("usage: safe-mode on|off"),
    };
    if ctx.frame_host().is_some() {
        ctx.send_input(app_client::Input::SafeMode(enabled));
    } else if let Some(dir) = ctx.data_dir()
        && let Err(err) = crate::settings::update_in_dir(dir, |s| s.safe_mode = enabled)
    {
        return Reply::err(format!("could not save settings: {err}"));
    }
    Reply::ok_text(if enabled {
        "safe mode enabled (Baseline tier, no audio, reduced motion)"
    } else {
        "safe mode disabled"
    })
}

/// Lists the registered gameplay backgrounds, marking the one shown now and the one drawn for
/// the game.
fn background_list(
    _registry: &Registry<ConsoleContext>,
    _cmd: &ParsedCommand,
    ctx: &mut ConsoleContext,
) -> Reply {
    let status = ctx.client_status().table_scene;
    let mut lines = vec![kv_line("active", TokenClass::Plain, status.active.name())];
    for scene in TABLE_SCENES {
        let mut text = scene.name().to_owned();
        if *scene == status.drawn {
            text.push_str(" (drawn for this game)");
        }
        lines.push(Line::plain(text));
    }
    Reply::ok(lines)
}

/// Shows the background drawn for the game again, without drawing another.
fn background_auto(
    _registry: &Registry<ConsoleContext>,
    _cmd: &ParsedCommand,
    ctx: &mut ConsoleContext,
) -> Reply {
    ctx.send_input(app_client::Input::ChooseTableScene(None));
    let drawn = ctx.set_active_table_scene(None);
    Reply::ok_text(format!("background: {} (drawn)", drawn.name()))
}

/// Shows the named background for the rest of this client session. An unknown name changes
/// nothing.
fn background(
    _registry: &Registry<ConsoleContext>,
    cmd: &ParsedCommand,
    ctx: &mut ConsoleContext,
) -> Reply {
    let name = match cmd.args.first() {
        Some(ParsedArg::Text(name)) => name.trim(),
        _ => "",
    };
    let Some(scene) = TableScene::named(TABLE_SCENES, name) else {
        let names: Vec<_> = TABLE_SCENES.iter().map(|scene| scene.name()).collect();
        return Reply::err(format!(
            "no background is named '{name}'; choose one of: {}",
            names.join(", ")
        ));
    };
    ctx.send_input(app_client::Input::ChooseTableScene(Some(scene)));
    ctx.set_active_table_scene(Some(scene));
    Reply::ok_text(format!("background: {name}"))
}

fn version_use(
    _registry: &Registry<ConsoleContext>,
    cmd: &ParsedCommand,
    ctx: &mut ConsoleContext,
) -> Reply {
    if cfg!(any(target_os = "ios", target_os = "android")) {
        return Reply::err("version use is only available on desktop");
    }
    let Some(ParsedArg::Keyword(target)) = cmd.args.first() else {
        return Reply::err("usage: version use previous|seed");
    };
    ctx.send_platform_request(app_client::command::Request::UseVersion(target.clone()));
    Reply::ok_text(format!(
        "requested next launch version '{target}' (restart or reload to apply)"
    ))
}

fn settings_reset(
    _registry: &Registry<ConsoleContext>,
    _cmd: &ParsedCommand,
    ctx: &mut ConsoleContext,
) -> Reply {
    if ctx.frame_host().is_some() {
        ctx.send_input(app_client::Input::ResetSettings);
    } else if let Some(dir) = ctx.data_dir()
        && let Err(err) = crate::settings::update_in_dir(dir, |s| {
            *s = app_client::settings::Settings::default();
        })
    {
        return Reply::err(format!("could not reset settings: {err}"));
    }
    Reply::ok_text("settings reset to defaults")
}

fn clear_dir_contents(dir: &std::path::Path) -> usize {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return 0;
    };
    let mut removed = 0;
    for entry in entries.flatten() {
        let path = entry.path();
        let ok = if entry.file_type().is_ok_and(|ft| ft.is_dir()) {
            std::fs::remove_dir_all(&path).is_ok()
        } else {
            std::fs::remove_file(&path).is_ok()
        };
        if ok {
            removed += 1;
        }
    }
    removed
}

fn cache_clear(
    _registry: &Registry<ConsoleContext>,
    _cmd: &ParsedCommand,
    _ctx: &mut ConsoleContext,
) -> Reply {
    let scans = vellum_host::Scans::app();
    let mut removed = 0;
    removed += clear_dir_contents(&scans.art);
    removed += clear_dir_contents(&scans.faces);
    removed += clear_dir_contents(&crate::places::frames_dir());
    removed += clear_dir_contents(&crate::places::out_dir());
    Reply::ok_text(format!("cleared {removed} cached items"))
}

fn report(
    _registry: &Registry<ConsoleContext>,
    cmd: &ParsedCommand,
    ctx: &mut ConsoleContext,
) -> Reply {
    if ctx.frame_host().is_some() {
        return ctx.dispatch_client(cmd.clone());
    }
    let description = match cmd.args.first() {
        Some(ParsedArg::Text(text)) => text.clone(),
        _ => String::new(),
    };
    let bugs_dir = ctx.data_dir().map_or_else(
        || {
            vellum_shell::Dirs::for_installed_app(vellum_shell::Profile::current())
                .map_or_else(vellum_session::bugs::dir, |dirs| dirs.bugs)
        },
        |dir| dir.join("bugs"),
    );
    let transcript = ctx.transcript_text();
    let sessions = ctx.sessions();
    match crate::bugs::write_console_report(&bugs_dir, description, transcript, sessions.as_deref())
    {
        Ok(path) => Reply::ok_text(format!("bug report saved in {path}")),
        Err(err) => Reply::err(err),
    }
}

fn save_export(
    _registry: &Registry<ConsoleContext>,
    cmd: &ParsedCommand,
    ctx: &mut ConsoleContext,
) -> Reply {
    if cfg!(any(target_os = "ios", target_os = "android")) {
        return Reply::err("save export is only available on desktop");
    }
    let Some(ParsedArg::Text(dest_str)) = cmd.args.first() else {
        return Reply::err("usage: save export <path>");
    };
    let src = ctx
        .sessions()
        .and_then(|s| s.status().replay)
        .or_else(|| ctx.offline_save().map(std::path::Path::to_path_buf));
    let Some(src) = src else {
        return Reply::err("no active save file to export");
    };
    let dest = std::path::Path::new(dest_str);
    if let Some(parent) = dest.parent()
        && !parent.as_os_str().is_empty()
        && let Err(err) = std::fs::create_dir_all(parent)
    {
        return Reply::err(format!("could not create {}: {err}", parent.display()));
    }
    match std::fs::copy(&src, dest) {
        Ok(_) => Reply::ok_text(format!("exported save to {}", dest.display())),
        Err(err) => Reply::err(format!("could not export save: {err}")),
    }
}
