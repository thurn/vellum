//! [`ConsoleGameHost`] implementation for the client's [`ConsoleContext`].

use std::path::{Path, PathBuf};

use vellum_console::Reply;
use vellum_session::console::ConsoleGameHost;
use vellum_session::protocol::{DecisionView, PlayerView, Status};
use vellum_session::replay::{ReplayFile, write_atomic};
use vellum_session::{CandidateIndex, Game, Rewind};

use super::ConsoleContext;

impl ConsoleGameHost for ConsoleContext {
    fn has_game(&self) -> bool {
        self.sessions()
            .is_some_and(|s| s.status().session.is_some())
            || self.offline_save().is_some()
    }

    fn snapshot(&mut self) -> Result<std::sync::Arc<vellum_session::InspectSnapshot>, Reply> {
        self.inspect_snapshot()
    }

    fn current_view(&mut self) -> Result<PlayerView, Reply> {
        if let Some(sessions) = self.sessions()
            && sessions.status().session.is_some()
            && let Some(update) = sessions.current()
        {
            return Ok(update.view);
        }
        self.read_game_or_save(Game::view)
    }

    fn read_game<R: Send + 'static>(
        &mut self,
        f: impl FnOnce(&mut Game) -> R + Send + 'static,
    ) -> Result<R, Reply> {
        self.read_game_or_save(f)
    }

    fn edit_game<R: Send + 'static>(
        &mut self,
        f: impl FnOnce(&mut Game) -> (R, Option<PlayerView>) + Send + 'static,
    ) -> Result<R, Reply> {
        self.edit_game_or_save(f)
    }

    fn choose_index(&mut self, index: usize, label: &str) -> Reply {
        let candidate_idx = CandidateIndex(index as u16);
        if let Some(sessions) = self.sessions()
            && sessions.status().session.is_some()
        {
            let (_, decision) = match open_decision_view(self) {
                Ok(pair) => pair,
                Err(reply) => return reply,
            };
            return match sessions.choose(decision.id, candidate_idx) {
                Ok(()) => Reply::ok_text(format!("chose [{index}] {label}")),
                Err(err) => Reply::err(format!("choose failed: {err}")),
            };
        }
        let result = self.with_game_or_save(move |game| {
            let Some(open) = game.open() else {
                return Err("no open decision".to_owned());
            };
            let answer = game
                .answer(open.id(), candidate_idx)
                .map_err(|err| err.to_string())?;
            game.choose(answer);
            while game.next_view().is_some() {}
            Ok(())
        });
        match result {
            Ok(Ok(())) => Reply::ok_text(format!("chose [{index}] {label}")),
            Ok(Err(msg)) => Reply::err(msg),
            Err(reply) => reply,
        }
    }

    fn delegate(&mut self) -> Reply {
        if let Some(sessions) = self.sessions()
            && sessions.status().session.is_some()
        {
            let (_, decision) = match open_decision_view(self) {
                Ok(pair) => pair,
                Err(reply) => return reply,
            };
            return match sessions.delegate(decision.id) {
                Ok(()) => Reply::ok_text("delegated open decision to AI"),
                Err(err) => Reply::err(format!("delegate failed: {err}")),
            };
        }
        let result = self.with_game_or_save(|game| {
            game.delegate(crate::sync::BUDGET)
                .map_err(|boxed| boxed.0.to_string())?;
            while game.next_view().is_some() {}
            Ok::<(), String>(())
        });
        match result {
            Ok(Ok(())) => Reply::ok_text("delegated open decision to AI"),
            Ok(Err(msg)) => Reply::err(format!("delegate failed: {msg}")),
            Err(reply) => reply,
        }
    }

    fn concede(&mut self) -> Reply {
        if let Some(sessions) = self.sessions() {
            let status = sessions.status();
            if let Some(session_id) = status.session {
                return match sessions.concede(session_id) {
                    Ok(()) => Reply::ok_text(format!("conceded game #{}", session_id.0)),
                    Err(err) => Reply::err(format!("concede failed: {err}")),
                };
            }
        }
        match self.with_game_or_save(|game| {
            game.concede();
        }) {
            Ok(()) => Reply::ok_text("conceded game"),
            Err(reply) => reply,
        }
    }

    fn undo(&mut self, count: usize) -> Reply {
        if let Some(sessions) = self.sessions()
            && sessions.status().session.is_some()
        {
            for step in 0..count {
                let (_, decision) = match open_decision_view(self) {
                    Ok(pair) => pair,
                    Err(reply) if step == 0 => return reply,
                    Err(_) => {
                        return Reply::ok_text(format!("undid {step} decision(s)"));
                    }
                };
                if let Err(err) = sessions.undo(decision.id) {
                    if step == 0 {
                        return Reply::err(format!("undo failed: {err}"));
                    }
                    return Reply::ok_text(format!(
                        "undid {step} decision(s) before stopping: {err}"
                    ));
                }
            }
            return Reply::ok_text(format!("undid {count} decision(s)"));
        }
        let result = self.with_game_or_save(move |game| {
            for step in 0..count {
                if let Err(err) = game.undo() {
                    if step == 0 {
                        return Err(format!("undo failed: {err}"));
                    }
                    return Ok(step);
                }
            }
            Ok(count)
        });
        match result {
            Ok(Ok(undone)) => Reply::ok_text(format!("undid {undone} decision(s)")),
            Ok(Err(msg)) => Reply::err(msg),
            Err(reply) => reply,
        }
    }

    fn checkpoints_replay(&mut self) -> Result<ReplayFile, Reply> {
        if let Some(sessions) = self.sessions()
            && let Some(replay) = sessions.current_replay()
        {
            return Ok(replay);
        }
        self.read_game_or_save(|game| game.replay().clone())
    }

    fn rewind(&mut self, rewind: &Rewind) -> Reply {
        if self.joined() {
            return Reply::err(JOINED);
        }
        if let Some(sessions) = self.sessions() {
            let status = sessions.status();
            if status.session.is_some() {
                return match sessions.rewind(None, rewind) {
                    Ok(rewound) => {
                        self.send_current_cards();
                        let id = rewound.session.map_or(0, |s| s.0);
                        Reply::ok_text(format!(
                            "rewound game #{id}; previous save kept at {}",
                            rewound.before.display()
                        ))
                    }
                    Err(err) => Reply::err(format!("rewind failed: {err}")),
                };
            }
            let save_name = status
                .replay
                .as_deref()
                .and_then(|p| p.file_stem())
                .and_then(|s| s.to_str())
                .map(str::to_owned)
                .or_else(|| {
                    (self.offline_save().is_none())
                        .then(|| sessions.saves().into_iter().next().map(|s| s.name))
                        .flatten()
                });
            if let Some(name) = save_name {
                return match sessions.rewind(Some(&name), rewind) {
                    Ok(rewound) => match sessions.resume_save(&name) {
                        Ok(resumed) => {
                            self.send_current_cards();
                            let id = resumed.session.map_or(0, |s| s.0);
                            Reply::ok_text(format!(
                                "rewound '{name}' and resumed as game #{id}; previous save kept at {}",
                                rewound.before.display()
                            ))
                        }
                        Err(err) => Reply::err(format!(
                            "rewound '{name}' (kept {}), but resume failed: {err}",
                            rewound.before.display()
                        )),
                    },
                    Err(err) => Reply::err(format!("rewind failed: {err}")),
                };
            }
        }
        let Some(path) = self.offline_save().map(Path::to_owned) else {
            return Reply::err("no game or save to rewind");
        };
        rewind_offline_save(&path, rewind)
    }
}

/// The refusal of a guest's `rewind` or `resume`: only the host's app runs the game.
pub(super) const JOINED: &str = "a guest cannot rewind or resume: the host's app runs the game";

fn open_decision_view(ctx: &mut ConsoleContext) -> Result<(PlayerView, DecisionView), Reply> {
    let view = ctx.current_view()?;
    let Status::Deciding { decision } = &view.status else {
        return Err(Reply::err("no open decision"));
    };
    let decision = decision.clone();
    Ok((view, decision))
}

fn rewind_offline_save(path: &Path, rewind: &Rewind) -> Reply {
    let file = match ReplayFile::load(path, &vellum_cards::CARDS) {
        Ok(file) => file,
        Err(err) => return Reply::err(format!("could not load {}: {err}", path.display())),
    };
    let rewound = match file.rewound(rewind) {
        Ok(rewound) => rewound,
        Err(err) => return Reply::err(format!("rewind failed: {err}")),
    };
    let before = before_path(path);
    if let Err(err) = std::fs::copy(path, &before) {
        return Reply::err(format!(
            "could not preserve save at {}: {err}",
            before.display()
        ));
    }
    let bytes = match rewound.to_bytes() {
        Ok(bytes) => bytes,
        Err(err) => return Reply::err(format!("could not encode replay: {err}")),
    };
    if let Err(err) = write_atomic(path, &bytes) {
        return Reply::err(format!("could not write {}: {err}", path.display()));
    }
    Reply::ok_text(format!(
        "rewound {}; previous save kept at {}",
        path.display(),
        before.display()
    ))
}

fn before_path(path: &Path) -> PathBuf {
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    let mut n = 1;
    loop {
        let before = path.with_file_name(format!("{stem}.before-{n}.json"));
        if !before.exists() {
            return before;
        }
        n += 1;
    }
}
