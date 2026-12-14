//! Console command runners for decisions (`decision`, `choose`, `pass`, `delegate`, `concede`,
//! `undo`) and time travel (`checkpoints`, `rewind decision`, `rewind turn`).

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use vellum_console::{
    CompletionContext as _, Line, ParsedArg, ParsedCommand, Registry, Reply, Span, TokenClass,
};
use vellum_session::protocol::{Candidate, DecisionView, PlayerView, Status};
use vellum_session::replay::{ReplayFile, write_atomic};
use vellum_session::{CandidateIndex, Rewind, RewindTo};

use super::ConsoleContext;
use super::complete::ViewOnlyContext;

/// Registers decision and time-travel command runners.
pub(super) fn register(registry: &mut Registry<ConsoleContext>) {
    registry.set_runner("decision", decision);
    registry.set_runner("choose", choose);
    registry.set_runner("pass", pass);
    registry.set_runner("delegate", delegate);
    registry.set_runner("concede", concede);
    registry.set_runner("undo", undo);
    registry.set_runner("checkpoints", checkpoints);
    registry.set_runner("rewind decision", rewind_decision);
    registry.set_runner("rewind turn", rewind_turn);
}

fn current_view(ctx: &mut ConsoleContext) -> Result<PlayerView, Reply> {
    if let Some(sessions) = ctx.sessions()
        && sessions.status().session.is_some()
        && let Some(update) = sessions.current()
    {
        return Ok(update.view);
    }
    ctx.read_game_or_save(vellum_session::Game::view)
}

fn open_decision_view(ctx: &mut ConsoleContext) -> Result<(PlayerView, DecisionView), Reply> {
    let view = current_view(ctx)?;
    let Status::Deciding { decision } = &view.status else {
        return Err(Reply::err("no open decision"));
    };
    let decision = decision.clone();
    Ok((view, decision))
}

fn decision(
    _registry: &Registry<ConsoleContext>,
    _cmd: &ParsedCommand,
    ctx: &mut ConsoleContext,
) -> Reply {
    let has_live = ctx.sessions().is_some_and(|s| s.status().session.is_some());
    if !has_live && ctx.offline_save().is_none() {
        return Reply::ok_text("no game in progress");
    }
    let view = match current_view(ctx) {
        Ok(view) => view,
        Err(reply) => return reply,
    };
    let Status::Deciding { decision } = &view.status else {
        return Reply::ok_text("no open decision");
    };
    let candidates = ViewOnlyContext(&view).candidates();
    let mut lines = Vec::with_capacity(candidates.len() + 1);
    lines.push(Line::from_spans(vec![
        Span::new(
            TokenClass::Keyword,
            format!("decision #{} ", decision.id.seq),
        ),
        Span::plain(format!(
            "{:?} ({} candidates)",
            decision.prompt.purpose,
            candidates.len()
        )),
    ]));
    for cand in candidates {
        lines.push(Line::from_spans(vec![
            Span::new(TokenClass::Number, format!("[{}] ", cand.index)),
            Span::plain(cand.label),
        ]));
    }
    Reply::ok(lines)
}

fn resolve_candidate_index(view: &PlayerView, query: &str) -> Result<(usize, String), Reply> {
    let candidates = ViewOnlyContext(view).candidates();
    if candidates.is_empty() {
        return Err(Reply::err("open decision has no candidates"));
    }
    if let Ok(idx) = query.parse::<usize>() {
        if let Some(cand) = candidates.get(idx) {
            return Ok((idx, cand.label.clone()));
        }
        return Err(Reply::err(format!(
            "candidate index {idx} out of range (0..{})",
            candidates.len()
        )));
    }
    if let Some(cand) = candidates
        .iter()
        .find(|cand| cand.label.eq_ignore_ascii_case(query))
    {
        return Ok((cand.index, cand.label.clone()));
    }
    let lower = query.to_ascii_lowercase();
    let matches: Vec<_> = candidates
        .iter()
        .filter(|cand| cand.label.to_ascii_lowercase().starts_with(&lower))
        .collect();
    match matches.as_slice() {
        [only] => Ok((only.index, only.label.clone())),
        [] => Err(Reply::err(format!(
            "no candidate matching '{query}'; run `decision` to list candidates"
        ))),
        many => {
            let names: Vec<_> = many.iter().map(|c| c.label.as_str()).collect();
            Err(Reply::err(format!(
                "ambiguous candidate '{query}': {}",
                names.join(", ")
            )))
        }
    }
}

fn choose_index(ctx: &mut ConsoleContext, index: usize, label: &str) -> Reply {
    let candidate_idx = CandidateIndex(index as u16);
    if let Some(sessions) = ctx.sessions()
        && sessions.status().session.is_some()
    {
        let (_, decision) = match open_decision_view(ctx) {
            Ok(pair) => pair,
            Err(reply) => return reply,
        };
        return match sessions.choose(decision.id, candidate_idx) {
            Ok(()) => Reply::ok_text(format!("chose [{index}] {label}")),
            Err(err) => Reply::err(format!("choose failed: {err}")),
        };
    }
    let result = ctx.with_game_or_save(move |game| {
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

fn choose(
    _registry: &Registry<ConsoleContext>,
    cmd: &ParsedCommand,
    ctx: &mut ConsoleContext,
) -> Reply {
    let Some(ParsedArg::Candidate(query)) = cmd.args.first() else {
        return Reply::err("missing candidate");
    };
    let (view, _) = match open_decision_view(ctx) {
        Ok(pair) => pair,
        Err(reply) => return reply,
    };
    let (index, label) = match resolve_candidate_index(&view, query) {
        Ok(found) => found,
        Err(reply) => return reply,
    };
    choose_index(ctx, index, &label)
}

fn pass(
    _registry: &Registry<ConsoleContext>,
    _cmd: &ParsedCommand,
    ctx: &mut ConsoleContext,
) -> Reply {
    let (_, decision) = match open_decision_view(ctx) {
        Ok(pair) => pair,
        Err(reply) => return reply,
    };
    let Some(index) = decision
        .candidates
        .iter()
        .position(|c| c.option == Candidate::Pass)
    else {
        return Reply::err(
            "open decision has no pass candidate; run `decision` to list candidates",
        );
    };
    choose_index(ctx, index, "Pass")
}

fn delegate(
    _registry: &Registry<ConsoleContext>,
    _cmd: &ParsedCommand,
    ctx: &mut ConsoleContext,
) -> Reply {
    if let Some(sessions) = ctx.sessions()
        && sessions.status().session.is_some()
    {
        let (_, decision) = match open_decision_view(ctx) {
            Ok(pair) => pair,
            Err(reply) => return reply,
        };
        return match sessions.delegate(decision.id) {
            Ok(()) => Reply::ok_text("delegated open decision to AI"),
            Err(err) => Reply::err(format!("delegate failed: {err}")),
        };
    }
    let result = ctx.with_game_or_save(|game| {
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

fn concede(
    _registry: &Registry<ConsoleContext>,
    _cmd: &ParsedCommand,
    ctx: &mut ConsoleContext,
) -> Reply {
    if let Some(sessions) = ctx.sessions() {
        let status = sessions.status();
        if let Some(session_id) = status.session {
            return match sessions.concede(session_id) {
                Ok(()) => Reply::ok_text(format!("conceded game #{}", session_id.0)),
                Err(err) => Reply::err(format!("concede failed: {err}")),
            };
        }
    }
    match ctx.with_game_or_save(|game| {
        game.concede();
    }) {
        Ok(()) => Reply::ok_text("conceded game"),
        Err(reply) => reply,
    }
}

fn undo(
    _registry: &Registry<ConsoleContext>,
    cmd: &ParsedCommand,
    ctx: &mut ConsoleContext,
) -> Reply {
    let count = match cmd.args.first() {
        Some(ParsedArg::Int(n)) => usize::try_from(*n).unwrap_or(1),
        _ => 1,
    };
    if let Some(sessions) = ctx.sessions()
        && sessions.status().session.is_some()
    {
        for step in 0..count {
            let (_, decision) = match open_decision_view(ctx) {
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
                return Reply::ok_text(format!("undid {step} decision(s) before stopping: {err}"));
            }
        }
        return Reply::ok_text(format!("undid {count} decision(s)"));
    }
    let result = ctx.with_game_or_save(move |game| {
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

fn checkpoints(
    _registry: &Registry<ConsoleContext>,
    _cmd: &ParsedCommand,
    ctx: &mut ConsoleContext,
) -> Reply {
    let replay = if let Some(sessions) = ctx.sessions()
        && let Some(replay) = sessions.current_replay()
    {
        replay
    } else {
        match ctx.read_game_or_save(|game| game.replay().clone()) {
            Ok(replay) => replay,
            Err(reply) => return reply,
        }
    };
    let decisions = replay.human_answer_count();
    let turns = replay.turn_checkpoints();
    let mut lines = Vec::new();
    lines.push(Line::from_spans(vec![
        Span::new(TokenClass::Keyword, "human decisions: "),
        Span::new(TokenClass::Number, decisions.to_string()),
        Span::new(
            TokenClass::Ghost,
            if decisions == 0 {
                " (none to rewind)".to_owned()
            } else {
                format!(" (`rewind decision 1`..`{decisions}`)")
            },
        ),
    ]));
    if turns.is_empty() {
        lines.push(Line::from_spans(vec![
            Span::new(TokenClass::Keyword, "turn checkpoints: "),
            Span::plain("none"),
        ]));
    } else {
        let mut turn_list = String::new();
        for (i, t) in turns.iter().enumerate() {
            if i > 0 {
                turn_list.push_str(", ");
            }
            let _ = write!(turn_list, "{t}");
        }
        lines.push(Line::from_spans(vec![
            Span::new(TokenClass::Keyword, "turn checkpoints: "),
            Span::new(TokenClass::Number, turn_list),
        ]));
    }
    Reply::ok(lines)
}

fn rewind_decision(
    _registry: &Registry<ConsoleContext>,
    cmd: &ParsedCommand,
    ctx: &mut ConsoleContext,
) -> Reply {
    let Some(ParsedArg::Checkpoint(n)) = cmd.args.first() else {
        return Reply::err("missing decision count");
    };
    let rewind = Rewind {
        to: RewindTo::Decisions(*n),
        reroll: cmd.has_flag("reroll"),
        reshuffle: cmd.has_flag("reshuffle"),
    };
    run_rewind(ctx, &rewind)
}

fn rewind_turn(
    _registry: &Registry<ConsoleContext>,
    cmd: &ParsedCommand,
    ctx: &mut ConsoleContext,
) -> Reply {
    let Some(ParsedArg::Checkpoint(n)) = cmd.args.first() else {
        return Reply::err("missing turn number");
    };
    let Ok(turn) = u16::try_from(*n) else {
        return Reply::err(format!("turn number {n} is too large"));
    };
    let rewind = Rewind {
        to: RewindTo::Turn(turn),
        reroll: cmd.has_flag("reroll"),
        reshuffle: cmd.has_flag("reshuffle"),
    };
    run_rewind(ctx, &rewind)
}

fn run_rewind(ctx: &mut ConsoleContext, rewind: &Rewind) -> Reply {
    if let Some(sessions) = ctx.sessions() {
        let status = sessions.status();
        if status.session.is_some() {
            return match sessions.rewind(None, rewind) {
                Ok(rewound) => {
                    ctx.send_current_cards();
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
                (ctx.offline_save().is_none())
                    .then(|| sessions.saves().into_iter().next().map(|s| s.name))
                    .flatten()
            });
        if let Some(name) = save_name {
            return match sessions.rewind(Some(&name), rewind) {
                Ok(rewound) => match sessions.resume_save(&name) {
                    Ok(resumed) => {
                        ctx.send_current_cards();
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
    let Some(path) = ctx.offline_save().map(Path::to_owned) else {
        return Reply::err("no game or save to rewind");
    };
    rewind_offline_save(&path, rewind)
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
