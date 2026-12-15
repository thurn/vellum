//! Console command grammar, registry, completion, syntax highlighting, and line editor.
//!
//! Shared by the in-game console overlay, the socket server, offline save mode, and tests.
//! Depends only on `serde` and `vellum_protocol`.

pub mod commands;
pub mod complete;
pub mod editor;
pub mod highlight;
pub mod history;
pub mod parse;
pub mod registry;
pub mod reply;
pub mod spec;

pub use complete::{
    CandidateItem, CheckpointItem, CheckpointKind, Completer, CompletionContext, Completions,
    EmptyContext, Item, ObjectSummary, longest_common_prefix, quote_if_needed,
};
pub use editor::{CompletionMenu, EditorAction, Key, LineEditor, ReverseSearch};
pub use highlight::highlight;
pub use history::{HISTORY_FILE_NAME, History, MAX_HISTORY_LINES};
pub use parse::{
    MAX_COMMAND_BYTES, ObjectRef, ParseError, ParsedArg, ParsedCommand, ParsedFlag, Token,
    ZONE_NAMES, expand_bang, parse_command, parse_line, parse_zone, split_commands, tokenize,
};
pub use registry::{Registry, Runner, help_runner, stub_runner};
pub use reply::{Line, Reply, Span, TokenClass};
pub use spec::{ArgKind, ArgSpec, CommandSpec, FlagSpec, ObjectFilter, Scope, Tier};
