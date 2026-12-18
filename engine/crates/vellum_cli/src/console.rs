//! `vellum_cli console --save <replay.json> <command line>...`: offline save mode for the debug
//! console. Loads a replay into a synchronous [`Game`], runs `Game` commands through the
//! [`vellum_console`] registry, writes the edited save beside the original (leaving the original
//! untouched), and replays the new file to its end as a check.

use std::io::{IsTerminal as _, Write as _};
use std::path::{Path, PathBuf};

use vellum_console::{Line, ParsedCommand, Registry, Reply, Span, TokenClass, quote_if_needed};
use vellum_search::Budget;
use vellum_session::console::{ConsoleGameHost, register_game_commands};
use vellum_session::protocol::{PlayerView, Status};
use vellum_session::{CandidateIndex, Game, ReplayFile, Rewind, SessionId};

use crate::Catalog;

const USAGE: &str = "usage: vellum_cli console --save <replay.json> <command line>...";

/// Search budget used when replaying or delegating offline saves.
const OFFLINE_BUDGET: Budget = Budget {
    iterations: 64,
    trees: 1,
    parallel: false,
};

/// Result of running a console command line against an offline save.
#[derive(Debug)]
pub struct ConsoleOutcome {
    pub reply: Reply,
    pub saved: Option<PathBuf>,
}

/// Entry point for `vellum_cli console`.
pub fn main(catalog: &'static Catalog, args: &[String]) -> Result<(), String> {
    let (save, command_args) = parse_args(args)?;
    let line = join_command_line(&command_args);
    let outcome = run_save(catalog, Path::new(&save), &line)?;
    if !outcome.reply.lines.is_empty() {
        let rendered = if std::io::stdout().is_terminal() {
            outcome.reply.to_ansi()
        } else {
            outcome.reply.to_plain_text()
        };
        println!("{rendered}");
    }
    if let Some(saved) = &outcome.saved {
        println!("saved {} (replayed ok)", saved.display());
    }
    if !outcome.reply.ok {
        return Err("console command failed".to_owned());
    }
    Ok(())
}

fn parse_args(args: &[String]) -> Result<(String, Vec<String>), String> {
    let mut save: Option<String> = None;
    let mut command: Vec<String> = Vec::new();
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if arg == "--save" && save.is_none() && command.is_empty() {
            let value = iter.next().ok_or_else(|| USAGE.to_owned())?;
            save = Some(value.clone());
        } else {
            command.push(arg.clone());
        }
    }
    let Some(save) = save else {
        return Err(USAGE.to_owned());
    };
    if command.is_empty() {
        return Err(USAGE.to_owned());
    }
    Ok((save, command))
}

fn join_command_line(args: &[String]) -> String {
    if args.len() == 1 {
        return args[0].clone();
    }
    args.iter()
        .map(|arg| {
            if arg.starts_with('"') && arg.ends_with('"') && arg.len() >= 2 {
                arg.clone()
            } else {
                quote_if_needed(arg)
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Loads `save_path`, runs `line` through the `vellum_console` registry, writes the edited save
/// beside `save_path` if modified, and replays the written file to its end as a check.
pub fn run_save(
    catalog: &'static Catalog,
    save_path: &Path,
    line: &str,
) -> Result<ConsoleOutcome, String> {
    let file = ReplayFile::load(save_path, catalog.cards)
        .map_err(|err| format!("could not load {}: {err}", save_path.display()))?;
    let (game, _) = Game::from_replay_with_shortcuts(
        catalog.cards,
        &file,
        SessionId(0),
        OFFLINE_BUDGET,
        catalog.shortcuts,
    )
    .map_err(|err| format!("could not replay {}: {err}", save_path.display()))?;

    let mut ctx = OfflineConsoleContext {
        catalog,
        save_path: save_path.to_owned(),
        file,
        game,
        modified: false,
    };
    let mut registry = Registry::with_defaults(false);
    registry.set_runner("status", status);
    register_game_commands(&mut registry);

    let reply = registry.run_line(line, None, &mut ctx);
    let saved = if reply.ok && ctx.modified {
        Some(save_verified(catalog, save_path, &ctx.file)?)
    } else {
        None
    };

    Ok(ConsoleOutcome { reply, saved })
}

struct OfflineConsoleContext {
    catalog: &'static Catalog,
    save_path: PathBuf,
    file: ReplayFile,
    game: Game,
    modified: bool,
}

impl ConsoleGameHost for OfflineConsoleContext {
    fn has_game(&self) -> bool {
        true
    }

    fn current_view(&mut self) -> Result<PlayerView, Reply> {
        Ok(self.game.view())
    }

    fn read_game<R: Send + 'static>(
        &mut self,
        f: impl FnOnce(&mut Game) -> R + Send + 'static,
    ) -> Result<R, Reply> {
        Ok(f(&mut self.game))
    }

    fn edit_game<R: Send + 'static>(
        &mut self,
        f: impl FnOnce(&mut Game) -> (R, Option<PlayerView>) + Send + 'static,
    ) -> Result<R, Reply> {
        let (result, _) = f(&mut self.game);
        self.file = self.game.replay().clone();
        self.modified = true;
        Ok(result)
    }

    fn choose_index(&mut self, index: usize, label: &str) -> Reply {
        let Some(open) = self.game.open() else {
            return Reply::err("no open decision");
        };
        let candidate_idx = CandidateIndex(index as u16);
        let answer = match self.game.answer(open.id(), candidate_idx) {
            Ok(answer) => answer,
            Err(err) => return Reply::err(err.to_string()),
        };
        self.game.choose(answer);
        while self.game.next_view().is_some() {}
        self.file = self.game.replay().clone();
        self.modified = true;
        Reply::ok_text(format!("chose [{index}] {label}"))
    }

    fn delegate(&mut self) -> Reply {
        if let Err(boxed) = self.game.delegate(OFFLINE_BUDGET) {
            return Reply::err(format!("delegate failed: {}", boxed.0));
        }
        while self.game.next_view().is_some() {}
        self.file = self.game.replay().clone();
        self.modified = true;
        Reply::ok_text("delegated open decision to AI")
    }

    fn concede(&mut self) -> Reply {
        self.game.concede();
        self.file = self.game.replay().clone();
        self.modified = true;
        Reply::ok_text("conceded game")
    }

    fn undo(&mut self, count: usize) -> Reply {
        let mut undone = 0;
        for step in 0..count {
            if let Err(err) = self.game.undo() {
                if step == 0 {
                    return Reply::err(format!("undo failed: {err}"));
                }
                break;
            }
            undone += 1;
        }
        self.file = self.game.replay().clone();
        self.modified = true;
        Reply::ok_text(format!("undid {undone} decision(s)"))
    }

    fn checkpoints_replay(&mut self) -> Result<ReplayFile, Reply> {
        Ok(self.file.clone())
    }

    fn rewind(&mut self, rewind: &Rewind) -> Reply {
        let rewound = match self.file.rewound(rewind) {
            Ok(rewound) => rewound,
            Err(err) => return Reply::err(format!("rewind failed: {err}")),
        };
        let (game, _) = match Game::from_replay_with_shortcuts(
            self.catalog.cards,
            &rewound,
            SessionId(0),
            OFFLINE_BUDGET,
            self.catalog.shortcuts,
        ) {
            Ok(pair) => pair,
            Err(err) => return Reply::err(format!("rewound save failed to replay: {err}")),
        };
        self.file = rewound;
        self.game = game;
        self.modified = true;
        Reply::ok_text(format!("rewound {}", self.save_path.display()))
    }
}

fn kv_line(key: &str, value_class: TokenClass, value: impl Into<String>) -> Line {
    Line::from_spans(vec![
        Span::new(TokenClass::Keyword, format!("{key}: ")),
        Span::new(value_class, value),
    ])
}

fn status(
    _registry: &Registry<OfflineConsoleContext>,
    _cmd: &ParsedCommand,
    ctx: &mut OfflineConsoleContext,
) -> Reply {
    let view = ctx.game.view();
    let decisions = ctx.file.human_answer_count();
    let decision_text = match &view.status {
        Status::Deciding { decision } => format!(
            "#{} {:?} ({} candidates)",
            decision.id.seq,
            decision.prompt.purpose,
            decision.candidates.len()
        ),
        _ => "none".to_owned(),
    };
    Reply::ok(vec![
        kv_line(
            "save",
            TokenClass::String,
            ctx.save_path.display().to_string(),
        ),
        kv_line(
            "game",
            TokenClass::Plain,
            format!("turn {}, {decisions} decisions", view.turn.number),
        ),
        kv_line("decision", TokenClass::Plain, decision_text),
    ])
}

/// Checks the staged replay before publishing it beside the original under an unused name.
fn save_verified(
    catalog: &Catalog,
    original: &Path,
    replay: &ReplayFile,
) -> Result<PathBuf, String> {
    let directory = original
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let write_error = |err| {
        format!(
            "could not stage an edited save in {}: {err}",
            directory.display()
        )
    };
    let bytes = replay.to_bytes().map_err(|err| err.to_string())?;
    let mut staged = tempfile::Builder::new()
        .suffix(".partial")
        .tempfile_in(directory)
        .map_err(write_error)?;
    staged.write_all(&bytes).map_err(write_error)?;
    staged.as_file().sync_all().map_err(write_error)?;

    let reloaded = ReplayFile::load(staged.path(), catalog.cards)
        .map_err(|err| format!("could not reload the staged save: {err}"))?;
    Game::replay_exactly_with_shortcuts(catalog.cards, &reloaded, SessionId(1), catalog.shortcuts)
        .map_err(|err| format!("edited save failed replay check: {err}"))?;

    let stem = original.file_stem().unwrap_or_default();
    let mut n = 0u64;
    loop {
        let mut name = stem.to_os_string();
        if n == 0 {
            name.push(".edited.json");
        } else {
            name.push(format!(".edited-{n}.json"));
        }
        let output = original.with_file_name(name);
        match staged.persist_noclobber(&output) {
            Ok(_) => return Ok(output),
            Err(err) if err.error.kind() == std::io::ErrorKind::AlreadyExists => {
                staged = err.file;
                n += 1;
            }
            Err(err) => {
                return Err(format!(
                    "could not write {}: {}",
                    output.display(),
                    err.error
                ));
            }
        }
    }
}
