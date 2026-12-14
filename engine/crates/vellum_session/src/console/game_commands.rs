//! Shared console command runners for decisions (`decision`, `choose`, `pass`, `delegate`,
//! `concede`, `undo`) and time travel (`checkpoints`, `rewind decision`, `rewind turn`).

use std::fmt::Write as _;

use vellum_console::{
    CompletionContext as _, Line, ParsedArg, ParsedCommand, Registry, Reply, Span, TokenClass,
};

use super::ConsoleGameHost;
use super::complete::ViewOnlyContext;
use crate::protocol::{Candidate, DecisionView, PlayerView, Status};
use crate::{Rewind, RewindTo};

/// Registers decision and time-travel command runners.
pub(super) fn register<C: ConsoleGameHost + 'static>(registry: &mut Registry<C>) {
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

fn open_decision_view<C: ConsoleGameHost>(
    ctx: &mut C,
) -> Result<(PlayerView, DecisionView), Reply> {
    let view = ctx.current_view()?;
    let Status::Deciding { decision } = &view.status else {
        return Err(Reply::err("no open decision"));
    };
    let decision = decision.clone();
    Ok((view, decision))
}

fn decision<C: ConsoleGameHost>(
    _registry: &Registry<C>,
    _cmd: &ParsedCommand,
    ctx: &mut C,
) -> Reply {
    if !ctx.has_game() {
        return Reply::ok_text("no game in progress");
    }
    let view = match ctx.current_view() {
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

fn choose<C: ConsoleGameHost>(_registry: &Registry<C>, cmd: &ParsedCommand, ctx: &mut C) -> Reply {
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
    ctx.choose_index(index, &label)
}

fn pass<C: ConsoleGameHost>(_registry: &Registry<C>, _cmd: &ParsedCommand, ctx: &mut C) -> Reply {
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
    ctx.choose_index(index, "Pass")
}

fn delegate<C: ConsoleGameHost>(
    _registry: &Registry<C>,
    _cmd: &ParsedCommand,
    ctx: &mut C,
) -> Reply {
    ctx.delegate()
}

fn concede<C: ConsoleGameHost>(
    _registry: &Registry<C>,
    _cmd: &ParsedCommand,
    ctx: &mut C,
) -> Reply {
    ctx.concede()
}

fn undo<C: ConsoleGameHost>(_registry: &Registry<C>, cmd: &ParsedCommand, ctx: &mut C) -> Reply {
    let count = match cmd.args.first() {
        Some(ParsedArg::Int(n)) => usize::try_from(*n).unwrap_or(1),
        _ => 1,
    };
    ctx.undo(count)
}

fn checkpoints<C: ConsoleGameHost>(
    _registry: &Registry<C>,
    _cmd: &ParsedCommand,
    ctx: &mut C,
) -> Reply {
    let replay = match ctx.checkpoints_replay() {
        Ok(replay) => replay,
        Err(reply) => return reply,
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

fn rewind_decision<C: ConsoleGameHost>(
    _registry: &Registry<C>,
    cmd: &ParsedCommand,
    ctx: &mut C,
) -> Reply {
    let Some(ParsedArg::Checkpoint(n)) = cmd.args.first() else {
        return Reply::err("missing decision count");
    };
    let rewind = Rewind {
        to: RewindTo::Decisions(*n),
        reroll: cmd.has_flag("reroll"),
        reshuffle: cmd.has_flag("reshuffle"),
    };
    ctx.rewind(&rewind)
}

fn rewind_turn<C: ConsoleGameHost>(
    _registry: &Registry<C>,
    cmd: &ParsedCommand,
    ctx: &mut C,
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
    ctx.rewind(&rewind)
}
