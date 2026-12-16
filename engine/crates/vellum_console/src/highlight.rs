//! Syntax and semantic highlighting for console input lines.

use crate::complete::{CheckpointKind, CompletionContext};
use crate::parse::{ParsedArg, parse_arg_value, split_commands, tokenize};
use crate::registry::Registry;
use crate::reply::{Span, TokenClass};
use crate::spec::{ArgKind, CommandSpec};

/// Highlights `line` into styled [`Span`]s using `registry` and `ctx`.
///
/// The concatenation of the returned spans' `text` always equals `line`.
pub fn highlight<C>(registry: &Registry<C>, line: &str, ctx: &dyn CompletionContext) -> Vec<Span> {
    let mut spans = Vec::new();
    let segments = split_commands(line);

    for (seg_idx, (offset, segment)) in segments.iter().enumerate() {
        if seg_idx > 0 {
            spans.push(Span::plain(";"));
        }
        highlight_segment(registry, segment, ctx, &mut spans);
        let _ = offset;
    }

    spans
}

fn highlight_segment<C>(
    registry: &Registry<C>,
    segment: &str,
    ctx: &dyn CompletionContext,
    out: &mut Vec<Span>,
) {
    let tokens = tokenize(segment);
    if tokens.is_empty() {
        if !segment.is_empty() {
            out.push(Span::plain(segment));
        }
        return;
    }

    let matched = registry.match_tokens(&tokens);
    let mut cursor = 0usize;

    let Some((spec, consumed)) = matched else {
        // Highlight unknown verb (or known verb with unknown subverb).
        let has_sub = !tokens[0].quoted && registry.has_subverbs(&tokens[0].value);
        // The word still being typed (nothing after it yet) is not an error while it could
        // still become a command, so typing `st` toward `status` is not drawn as a mistake.
        let typing = |idx: usize, tok: &crate::parse::Token| {
            idx + 1 == tokens.len()
                && tok.span.end == segment.len()
                && !tok.quoted
                && registry.specs().any(|spec| {
                    let word = if idx == 0 {
                        Some(spec.verb())
                    } else {
                        spec.subverb().filter(|_| spec.verb() == tokens[0].value)
                    };
                    word.is_some_and(|word| word.starts_with(tok.value.as_str()))
                })
        };
        for (idx, tok) in tokens.iter().enumerate() {
            push_gap(segment, cursor, tok.span.start, out);
            let class = if idx <= 1 && typing(idx, tok) {
                TokenClass::Plain
            } else if idx == 0 {
                if has_sub && tokens.len() >= 2 {
                    TokenClass::Verb
                } else {
                    TokenClass::Error
                }
            } else if (idx == 1 && has_sub) || tok.unclosed {
                TokenClass::Error
            } else if tok.quoted {
                TokenClass::String
            } else {
                TokenClass::Plain
            };
            out.push(Span::new(class, &segment[tok.span.clone()]));
            cursor = tok.span.end;
        }
        if cursor < segment.len() {
            out.push(Span::plain(&segment[cursor..]));
        }
        return;
    };

    // Highlight verb (and optional subverb).
    for tok in &tokens[..consumed] {
        push_gap(segment, cursor, tok.span.start, out);
        out.push(Span::new(TokenClass::Verb, &segment[tok.span.clone()]));
        cursor = tok.span.end;
    }

    // Highlight flags and positional arguments.
    let mut positional_idx = 0usize;
    let mut expect_flag_value: Option<(&'static str, ArgKind)> = None;

    for tok in &tokens[consumed..] {
        push_gap(segment, cursor, tok.span.start, out);
        let raw = &segment[tok.span.clone()];

        let class = if tok.unclosed {
            expect_flag_value = None;
            TokenClass::Error
        } else if let Some((flag_name, kind)) = expect_flag_value.take() {
            classify_arg(spec, flag_name, kind, &tok.value, tok.quoted, ctx)
        } else if !tok.quoted
            && let Some(flag_name) = tok.value.strip_prefix("--")
        {
            if let Some(flag_spec) = spec.flags.iter().find(|f| f.name == flag_name) {
                if let Some(kind) = flag_spec.value {
                    expect_flag_value = Some((flag_spec.name, kind));
                }
                TokenClass::Flag
            } else {
                TokenClass::Error
            }
        } else if let Some(arg_spec) = spec.args.get(positional_idx) {
            positional_idx += 1;
            classify_arg(
                spec,
                arg_spec.name,
                arg_spec.kind,
                &tok.value,
                tok.quoted,
                ctx,
            )
        } else if spec
            .args
            .last()
            .is_some_and(|a| matches!(a.kind, ArgKind::Text))
        {
            TokenClass::String
        } else {
            TokenClass::Error
        };

        out.push(Span::new(class, raw));
        cursor = tok.span.end;
    }

    if cursor < segment.len() {
        out.push(Span::plain(&segment[cursor..]));
    }
}

fn push_gap(segment: &str, cursor: usize, start: usize, out: &mut Vec<Span>) {
    if start > cursor {
        out.push(Span::plain(&segment[cursor..start]));
    }
}

fn classify_arg(
    spec: &CommandSpec,
    arg_name: &str,
    kind: ArgKind,
    value: &str,
    quoted: bool,
    ctx: &dyn CompletionContext,
) -> TokenClass {
    let Ok(parsed) = parse_arg_value(arg_name, kind, value) else {
        return TokenClass::Error;
    };
    match (kind, parsed) {
        (ArgKind::Keyword(_) | ArgKind::Zone, _) => TokenClass::Keyword,
        (ArgKind::Int { .. }, _) => TokenClass::Number,
        (ArgKind::Object(filter), ParsedArg::Object(obj_ref)) => {
            if ctx.resolve_object(&obj_ref, filter) {
                TokenClass::ObjectRef
            } else {
                TokenClass::Error
            }
        }
        (ArgKind::Player, ParsedArg::Player(name)) => {
            if ctx.resolve_player(&name) {
                TokenClass::Keyword
            } else {
                TokenClass::Error
            }
        }
        (ArgKind::CounterKind, ParsedArg::CounterKind(name)) => {
            if ctx.resolve_counter_kind(&name) {
                if quoted {
                    TokenClass::String
                } else {
                    TokenClass::Keyword
                }
            } else {
                TokenClass::Error
            }
        }
        (ArgKind::Candidate, ParsedArg::Candidate(text)) => {
            if ctx.resolve_candidate(&text) {
                if text.parse::<usize>().is_ok() {
                    TokenClass::Number
                } else {
                    TokenClass::String
                }
            } else {
                TokenClass::Error
            }
        }
        (ArgKind::Card, ParsedArg::Card(name)) => {
            if ctx.resolve_card(&name) {
                TokenClass::String
            } else {
                TokenClass::Error
            }
        }
        (ArgKind::Save, ParsedArg::Save(name)) => {
            if ctx.resolve_save(&name) {
                TokenClass::String
            } else {
                TokenClass::Error
            }
        }
        (ArgKind::Checkpoint, ParsedArg::Checkpoint(index)) => {
            let cp_kind = match spec.name {
                "rewind decision" => Some(CheckpointKind::Decision),
                "rewind turn" => Some(CheckpointKind::Turn),
                _ => None,
            };
            if ctx.resolve_checkpoint(cp_kind, index) {
                TokenClass::Number
            } else {
                TokenClass::Error
            }
        }
        (ArgKind::Text, _) => TokenClass::String,
        _ => TokenClass::Error,
    }
}
