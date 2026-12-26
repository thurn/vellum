//! Lexer, object reference parser, `;` command splitting, `!!` expansion, and command parser.

use std::fmt;
use std::ops::Range;

use vellum_protocol::protocol::{ObjectId, ZoneName};

use crate::registry::Registry;
use crate::spec::{ArgKind, CommandSpec};

/// Canonical lowercase zone names accepted by the console grammar.
pub const ZONE_NAMES: &[(&str, ZoneName)] = &[
    ("ante", ZoneName::Ante),
    ("battlefield", ZoneName::Battlefield),
    ("command", ZoneName::Command),
    ("exile", ZoneName::Exile),
    ("graveyard", ZoneName::Graveyard),
    ("hand", ZoneName::Hand),
    ("library", ZoneName::Library),
    ("sideboard", ZoneName::Sideboard),
    ("stack", ZoneName::Stack),
];

/// Parses a zone name case-insensitively.
pub fn parse_zone(text: &str) -> Option<ZoneName> {
    ZONE_NAMES
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(text))
        .map(|(_, zone)| *zone)
}

/// One lexical token extracted from a console command segment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    /// Byte range in the segment slice.
    pub span: Range<usize>,
    /// Unquoted text value of the token.
    pub value: String,
    /// Whether the token used double quotes.
    pub quoted: bool,
    /// Whether an opening double quote was not closed before the end of input.
    pub unclosed: bool,
}

/// Tokenizes one command segment (without `;` separators), supporting double quotes and
/// `\"` / `\\` escapes inside quotes.
pub fn tokenize(input: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let bytes = input.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }

        let start = i;
        let mut value = String::new();
        let mut quoted = false;
        let mut unclosed = false;

        while i < bytes.len() {
            let b = bytes[i];
            if b.is_ascii_whitespace() {
                break;
            }
            if b == b'"' {
                quoted = true;
                i += 1;
                let mut closed = false;
                while i < bytes.len() {
                    let ch = input[i..].chars().next().expect("valid utf-8 boundary");
                    if ch == '\\' && i + 1 < bytes.len() {
                        let next = input[i + 1..].chars().next().expect("valid utf-8 boundary");
                        if next == '"' || next == '\\' {
                            value.push(next);
                            i += 1 + next.len_utf8();
                            continue;
                        }
                    }
                    if ch == '"' {
                        i += 1;
                        closed = true;
                        break;
                    }
                    value.push(ch);
                    i += ch.len_utf8();
                }
                if !closed {
                    unclosed = true;
                }
            } else {
                let ch = input[i..].chars().next().expect("valid utf-8 boundary");
                value.push(ch);
                i += ch.len_utf8();
            }
        }

        tokens.push(Token {
            span: start..i,
            value,
            quoted,
            unclosed,
        });
    }

    tokens
}

/// Splits a console line on unquoted `;` into `(byte_offset, segment)` pairs.
pub fn split_commands(line: &str) -> Vec<(usize, &str)> {
    let mut segments = Vec::new();
    let bytes = line.as_bytes();
    let mut start = 0;
    let mut in_quotes = false;
    let mut i = 0;

    while i < bytes.len() {
        let b = bytes[i];
        if in_quotes {
            if b == b'\\' && i + 1 < bytes.len() {
                i += 2;
                continue;
            }
            if b == b'"' {
                in_quotes = false;
            }
        } else if b == b'"' {
            in_quotes = true;
        } else if b == b';' {
            segments.push((start, &line[start..i]));
            start = i + 1;
        }
        i += 1;
    }
    segments.push((start, &line[start..]));
    segments
}

/// Maximum length in bytes of a console command line or editor buffer (64 KiB).
pub const MAX_COMMAND_BYTES: usize = 65_536;

/// Expands unquoted `!!` references to the previous command in history.
pub fn expand_bang(line: &str, last_command: Option<&str>) -> Result<String, ParseError> {
    if line.len() > MAX_COMMAND_BYTES {
        return Err(ParseError::CommandTooLong {
            max_bytes: MAX_COMMAND_BYTES,
        });
    }
    let mut out = String::with_capacity(line.len());
    let bytes = line.as_bytes();
    let mut in_quotes = false;
    let mut i = 0;

    while i < bytes.len() {
        if in_quotes {
            let ch = line[i..].chars().next().expect("valid utf-8 boundary");
            if ch == '\\' && i + 1 < bytes.len() {
                let next = line[i + 1..].chars().next().expect("valid utf-8 boundary");
                if out.len() + 1 + next.len_utf8() > MAX_COMMAND_BYTES {
                    return Err(ParseError::CommandTooLong {
                        max_bytes: MAX_COMMAND_BYTES,
                    });
                }
                out.push(ch);
                out.push(next);
                i += 1 + next.len_utf8();
                continue;
            }
            if ch == '"' {
                in_quotes = false;
            }
            if out.len() + ch.len_utf8() > MAX_COMMAND_BYTES {
                return Err(ParseError::CommandTooLong {
                    max_bytes: MAX_COMMAND_BYTES,
                });
            }
            out.push(ch);
            i += ch.len_utf8();
        } else if bytes[i] == b'"' {
            in_quotes = true;
            if out.len() + 1 > MAX_COMMAND_BYTES {
                return Err(ParseError::CommandTooLong {
                    max_bytes: MAX_COMMAND_BYTES,
                });
            }
            out.push('"');
            i += 1;
        } else if bytes[i] == b'!' && i + 1 < bytes.len() && bytes[i + 1] == b'!' {
            let prev = last_command.ok_or(ParseError::NoPreviousCommand)?;
            if out.len().saturating_add(prev.len()) > MAX_COMMAND_BYTES {
                return Err(ParseError::CommandTooLong {
                    max_bytes: MAX_COMMAND_BYTES,
                });
            }
            out.push_str(prev);
            i += 2;
        } else {
            let ch = line[i..].chars().next().expect("valid utf-8 boundary");
            if out.len() + ch.len_utf8() > MAX_COMMAND_BYTES {
                return Err(ParseError::CommandTooLong {
                    max_bytes: MAX_COMMAND_BYTES,
                });
            }
            out.push(ch);
            i += ch.len_utf8();
        }
    }

    Ok(out)
}

/// A parsed reference to a game object.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ObjectRef {
    /// A stable object slot id printed by `status` and `decision`, e.g. `@42`.
    Id(ObjectId),
    /// The 1-based `index`th object with `name` in view order, e.g. `Island#2`.
    Indexed { name: String, index: usize },
    /// An object named `name` (first or unique match), e.g. `"Necrotic Ooze"`.
    Name(String),
}

impl ObjectRef {
    /// Parses an object reference token (`@id`, `Name#n`, or `Name`).
    pub fn parse(text: &str) -> Result<Self, ParseError> {
        if text.is_empty() {
            return Err(ParseError::InvalidArgument {
                arg: "object".to_owned(),
                value: text.to_owned(),
                expected: "an object name, Name#n, or @id".to_owned(),
            });
        }
        if let Some(rest) = text.strip_prefix('@') {
            let id = rest
                .parse::<u16>()
                .map_err(|_| ParseError::InvalidArgument {
                    arg: "object".to_owned(),
                    value: text.to_owned(),
                    expected: "a numeric object id after '@'".to_owned(),
                })?;
            return Ok(Self::Id(ObjectId(id)));
        }
        if let Some((name, idx_str)) = text.rsplit_once('#') {
            if name.is_empty() {
                return Err(ParseError::InvalidArgument {
                    arg: "object".to_owned(),
                    value: text.to_owned(),
                    expected: "an object name before '#'".to_owned(),
                });
            }
            let index = idx_str
                .parse::<usize>()
                .ok()
                .filter(|&n| n >= 1)
                .ok_or_else(|| ParseError::InvalidArgument {
                    arg: "object".to_owned(),
                    value: text.to_owned(),
                    expected: "a positive integer after '#'".to_owned(),
                })?;
            return Ok(Self::Indexed {
                name: name.to_owned(),
                index,
            });
        }
        Ok(Self::Name(text.to_owned()))
    }
}

/// A validated positional or flag argument value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParsedArg {
    Keyword(String),
    Int(i64),
    Object(ObjectRef),
    Player(String),
    Zone(ZoneName),
    CounterKind(String),
    Candidate(String),
    Card(String),
    Save(String),
    Checkpoint(u32),
    Text(String),
}

/// A parsed `--flag` option and its optional value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedFlag {
    pub name: &'static str,
    pub value: Option<ParsedArg>,
}

/// A fully parsed and validated console command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedCommand {
    pub name: &'static str,
    pub args: Vec<ParsedArg>,
    pub flags: Vec<ParsedFlag>,
}

impl ParsedCommand {
    /// Returns whether the boolean or valued flag `name` was supplied.
    pub fn has_flag(&self, name: &str) -> bool {
        self.flags.iter().any(|flag| flag.name == name)
    }

    /// Returns the value of flag `name`, if supplied.
    pub fn flag_value(&self, name: &str) -> Option<&ParsedArg> {
        self.flags
            .iter()
            .find(|flag| flag.name == name)
            .and_then(|flag| flag.value.as_ref())
    }
}

/// Why a console command failed to parse.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParseError {
    Empty,
    NoPreviousCommand,
    CommandTooLong {
        max_bytes: usize,
    },
    UnclosedQuote,
    UnknownCommand(String),
    UnknownFlag {
        command: &'static str,
        flag: String,
    },
    MissingFlagValue {
        flag: &'static str,
    },
    MissingArgument {
        command: &'static str,
        arg: &'static str,
    },
    TooManyArguments {
        command: &'static str,
        unexpected: String,
    },
    InvalidArgument {
        arg: String,
        value: String,
        expected: String,
    },
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "empty command"),
            Self::NoPreviousCommand => write!(f, "no previous command for '!!'"),
            Self::CommandTooLong { max_bytes } => {
                write!(f, "command exceeds maximum length of {max_bytes} bytes")
            }
            Self::UnclosedQuote => write!(f, "unclosed double quote"),
            Self::UnknownCommand(name) => write!(f, "unknown command '{name}'"),
            Self::UnknownFlag { command, flag } => {
                write!(f, "unknown flag '--{flag}' for '{command}'")
            }
            Self::MissingFlagValue { flag } => write!(f, "flag '--{flag}' requires a value"),
            Self::MissingArgument { command, arg } => {
                write!(f, "missing required argument '<{arg}>' for '{command}'")
            }
            Self::TooManyArguments {
                command,
                unexpected,
            } => write!(f, "unexpected argument '{unexpected}' for '{command}'"),
            Self::InvalidArgument {
                arg,
                value,
                expected,
            } => write!(
                f,
                "invalid value '{value}' for '<{arg}>': expected {expected}"
            ),
        }
    }
}

impl std::error::Error for ParseError {}

/// Parses a single argument token according to `kind`.
pub fn parse_arg_value(
    arg_name: &str,
    kind: ArgKind,
    value: &str,
) -> Result<ParsedArg, ParseError> {
    match kind {
        ArgKind::Keyword(allowed) => allowed
            .iter()
            .find(|kw| kw.eq_ignore_ascii_case(value))
            .map(|&kw| ParsedArg::Keyword(kw.to_owned()))
            .ok_or_else(|| ParseError::InvalidArgument {
                arg: arg_name.to_owned(),
                value: value.to_owned(),
                expected: allowed.join(" | "),
            }),
        ArgKind::Int { min, max } => {
            let n = value
                .parse::<i64>()
                .map_err(|_| ParseError::InvalidArgument {
                    arg: arg_name.to_owned(),
                    value: value.to_owned(),
                    expected: format!("an integer in {min}..={max}"),
                })?;
            if n < min || n > max {
                return Err(ParseError::InvalidArgument {
                    arg: arg_name.to_owned(),
                    value: value.to_owned(),
                    expected: format!("an integer in {min}..={max}"),
                });
            }
            Ok(ParsedArg::Int(n))
        }
        ArgKind::Object(_) => ObjectRef::parse(value).map(ParsedArg::Object),
        ArgKind::Player => Ok(ParsedArg::Player(value.to_owned())),
        ArgKind::Zone => {
            parse_zone(value)
                .map(ParsedArg::Zone)
                .ok_or_else(|| ParseError::InvalidArgument {
                    arg: arg_name.to_owned(),
                    value: value.to_owned(),
                    expected: ZONE_NAMES
                        .iter()
                        .map(|(n, _)| *n)
                        .collect::<Vec<_>>()
                        .join(", "),
                })
        }
        ArgKind::CounterKind => Ok(ParsedArg::CounterKind(value.to_owned())),
        ArgKind::Candidate => Ok(ParsedArg::Candidate(value.to_owned())),
        ArgKind::Card => Ok(ParsedArg::Card(value.to_owned())),
        ArgKind::Save => Ok(ParsedArg::Save(value.to_owned())),
        ArgKind::Checkpoint => value
            .parse::<u32>()
            .map(ParsedArg::Checkpoint)
            .map_err(|_| ParseError::InvalidArgument {
                arg: arg_name.to_owned(),
                value: value.to_owned(),
                expected: "a non-negative checkpoint index".to_owned(),
            }),
        ArgKind::Text => Ok(ParsedArg::Text(value.to_owned())),
    }
}

/// Parses one command segment (no `;`) against `registry`.
pub fn parse_command<C>(registry: &Registry<C>, input: &str) -> Result<ParsedCommand, ParseError> {
    let tokens = tokenize(input);
    if tokens.is_empty() {
        return Err(ParseError::Empty);
    }
    if tokens.iter().any(|t| t.unclosed) {
        return Err(ParseError::UnclosedQuote);
    }

    let Some((spec, consumed)) = registry.match_tokens(&tokens) else {
        let name = if tokens.len() >= 2 && registry.has_subverbs(&tokens[0].value) {
            format!("{} {}", tokens[0].value, tokens[1].value)
        } else {
            tokens[0].value.clone()
        };
        return Err(ParseError::UnknownCommand(name));
    };

    parse_args_and_flags(spec, &tokens[consumed..])
}

/// Parses a full console line, expanding `!!` and splitting on `;`.
pub fn parse_line<C>(
    registry: &Registry<C>,
    line: &str,
    last_command: Option<&str>,
) -> Result<Vec<ParsedCommand>, ParseError> {
    let expanded = expand_bang(line, last_command)?;
    let mut commands = Vec::new();
    for (_, segment) in split_commands(&expanded) {
        if segment.trim().is_empty() {
            continue;
        }
        commands.push(parse_command(registry, segment)?);
    }
    if commands.is_empty() {
        return Err(ParseError::Empty);
    }
    Ok(commands)
}

fn parse_args_and_flags(spec: &CommandSpec, tokens: &[Token]) -> Result<ParsedCommand, ParseError> {
    let mut positional: Vec<String> = Vec::new();
    let mut flags: Vec<ParsedFlag> = Vec::new();
    let mut i = 0;

    while i < tokens.len() {
        let tok = &tokens[i];
        if !tok.quoted
            && let Some(flag_name) = tok.value.strip_prefix("--")
        {
            let flag_spec = spec
                .flags
                .iter()
                .find(|f| f.name == flag_name)
                .ok_or_else(|| ParseError::UnknownFlag {
                    command: spec.name,
                    flag: flag_name.to_owned(),
                })?;
            let value = if let Some(kind) = flag_spec.value {
                i += 1;
                let val_tok = tokens.get(i).ok_or(ParseError::MissingFlagValue {
                    flag: flag_spec.name,
                })?;
                Some(parse_arg_value(flag_spec.name, kind, &val_tok.value)?)
            } else {
                None
            };
            flags.push(ParsedFlag {
                name: flag_spec.name,
                value,
            });
            i += 1;
            continue;
        }
        positional.push(tok.value.clone());
        i += 1;
    }

    // If the final argument is `Text`, join any trailing positional tokens with spaces so
    // commands like `report card stuck in hand` or `find mana drain` work without quotes.
    if let Some(last_spec) = spec.args.last()
        && matches!(last_spec.kind, ArgKind::Text)
        && positional.len() > spec.args.len()
    {
        let keep = spec.args.len() - 1;
        let joined = positional[keep..].join(" ");
        positional.truncate(keep);
        positional.push(joined);
    }

    if positional.len() > spec.args.len() {
        return Err(ParseError::TooManyArguments {
            command: spec.name,
            unexpected: positional[spec.args.len()].clone(),
        });
    }

    let mut args = Vec::with_capacity(positional.len());
    for (idx, arg_spec) in spec.args.iter().enumerate() {
        if let Some(raw) = positional.get(idx) {
            args.push(parse_arg_value(arg_spec.name, arg_spec.kind, raw)?);
        } else if !arg_spec.optional {
            return Err(ParseError::MissingArgument {
                command: spec.name,
                arg: arg_spec.name,
            });
        }
    }

    Ok(ParsedCommand {
        name: spec.name,
        args,
        flags,
    })
}
