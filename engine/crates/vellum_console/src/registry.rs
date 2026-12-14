//! The command registry, command dispatch, and spec-generated `help`.

use crate::commands;
use crate::parse::{ParsedArg, ParsedCommand, Token, parse_line};
use crate::reply::{Line, Reply, Span, TokenClass};
use crate::spec::{CommandSpec, Tier};

/// Function signature for a registered command runner.
pub type Runner<C> = fn(&Registry<C>, &ParsedCommand, &mut C) -> Reply;

/// Default stub runner installed for every command until its ticket wires the real handler.
pub fn stub_runner<C>(_registry: &Registry<C>, _cmd: &ParsedCommand, _ctx: &mut C) -> Reply {
    Reply::not_implemented()
}

/// Built-in runner for `help [command]`, generated directly from the registered specs.
pub fn help_runner<C>(registry: &Registry<C>, cmd: &ParsedCommand, _ctx: &mut C) -> Reply {
    let query = match cmd.args.first() {
        Some(ParsedArg::Text(text)) => Some(text.as_str()),
        _ => None,
    };
    registry.help(query)
}

struct Entry<C> {
    spec: CommandSpec,
    runner: Runner<C>,
}

/// Single registry of console commands shared by the overlay, socket, offline mode, and tests.
pub struct Registry<C = ()> {
    entries: Vec<Entry<C>>,
    include_tools: bool,
}

impl<C> Default for Registry<C> {
    fn default() -> Self {
        Self::with_defaults(cfg!(feature = "tools"))
    }
}

impl<C> Registry<C> {
    /// Creates an empty registry.
    pub fn empty(include_tools: bool) -> Self {
        Self {
            entries: Vec::new(),
            include_tools,
        }
    }

    /// Creates a registry populated with every command in the grammar specification.
    ///
    /// When `include_tools` is `false`, [`Tier::Tools`] commands are omitted.
    pub fn with_defaults(include_tools: bool) -> Self {
        let mut registry = Self::empty(include_tools);
        commands::register_all(&mut registry);
        registry
    }

    /// Registers a command specification with its runner.
    ///
    /// Commands with [`Tier::Tools`] are skipped unless this registry includes tools commands.
    pub fn register(&mut self, spec: CommandSpec, runner: Runner<C>) {
        if spec.tier == Tier::Tools && !self.include_tools {
            return;
        }
        if let Some(existing) = self.entries.iter_mut().find(|e| e.spec.name == spec.name) {
            existing.spec = spec;
            existing.runner = runner;
        } else {
            self.entries.push(Entry { spec, runner });
        }
    }

    /// Replaces the runner for an already-registered command. Returns `false` if not found.
    pub fn set_runner(&mut self, name: &str, runner: Runner<C>) -> bool {
        if let Some(entry) = self.entries.iter_mut().find(|e| e.spec.name == name) {
            entry.runner = runner;
            true
        } else {
            false
        }
    }

    /// Looks up a command specification by its exact registered name.
    pub fn get(&self, name: &str) -> Option<&CommandSpec> {
        self.entries
            .iter()
            .find(|e| e.spec.name == name)
            .map(|e| &e.spec)
    }

    /// Iterates over every registered command specification in registration order.
    pub fn specs(&self) -> impl Iterator<Item = &CommandSpec> {
        self.entries.iter().map(|e| &e.spec)
    }

    /// Returns whether any registered command starts with `verb` and has a subverb.
    pub fn has_subverbs(&self, verb: &str) -> bool {
        self.entries
            .iter()
            .any(|e| e.spec.verb() == verb && e.spec.subverb().is_some())
    }

    /// Lists all subverbs registered under `verb`.
    pub fn subverbs(&self, verb: &str) -> Vec<&CommandSpec> {
        self.entries
            .iter()
            .filter(|e| e.spec.verb() == verb && e.spec.subverb().is_some())
            .map(|e| &e.spec)
            .collect()
    }

    /// Matches leading tokens against registered commands, preferring a two-word
    /// `verb subverb` match over a one-word `verb` match.
    ///
    /// Returns the matching spec and the number of leading tokens consumed (1 or 2).
    pub fn match_tokens(&self, tokens: &[Token]) -> Option<(&CommandSpec, usize)> {
        let first = tokens.first()?;
        if first.quoted {
            return None;
        }
        if let Some(second) = tokens.get(1)
            && !second.quoted
            && let Some(entry) = self.entries.iter().find(|e| {
                e.spec.verb() == first.value && e.spec.subverb() == Some(second.value.as_str())
            })
        {
            return Some((&entry.spec, 2));
        }
        self.entries
            .iter()
            .find(|e| e.spec.verb() == first.value && e.spec.subverb().is_none())
            .map(|e| (&e.spec, 1))
    }

    /// Runs a single already-parsed command.
    pub fn dispatch(&self, cmd: &ParsedCommand, ctx: &mut C) -> Reply {
        let Some(entry) = self.entries.iter().find(|e| e.spec.name == cmd.name) else {
            return Reply::err(format!("error: unknown command '{}'", cmd.name));
        };
        (entry.runner)(self, cmd, ctx)
    }

    /// Parses and runs a console line (with `!!` expansion and `;` chaining).
    pub fn run_line(&self, line: &str, last_command: Option<&str>, ctx: &mut C) -> Reply {
        let commands = match parse_line(self, line, last_command) {
            Ok(cmds) => cmds,
            Err(err) => return Reply::err(format!("error: {err}")),
        };
        let mut lines = Vec::new();
        for cmd in &commands {
            let reply = self.dispatch(cmd, ctx);
            lines.extend(reply.lines);
            if !reply.ok {
                return Reply { ok: false, lines };
            }
        }
        Reply::ok(lines)
    }

    /// Generates `help [command]` output directly from registered command specs.
    pub fn help(&self, query: Option<&str>) -> Reply {
        let Some(query) = query.map(str::trim).filter(|q| !q.is_empty()) else {
            let mut lines = Vec::with_capacity(self.entries.len());
            for entry in &self.entries {
                lines.push(Line::from_spans(vec![
                    Span::new(TokenClass::Verb, entry.spec.name),
                    Span::plain(format!(" — {}", entry.spec.summary)),
                ]));
            }
            return Reply::ok(lines);
        };

        let matching: Vec<&CommandSpec> = self
            .entries
            .iter()
            .filter(|e| e.spec.name == query || e.spec.verb() == query)
            .map(|e| &e.spec)
            .collect();

        if matching.is_empty() {
            return Reply::err(format!("error: unknown command '{query}'"));
        }

        let mut lines = Vec::new();
        for (idx, spec) in matching.iter().enumerate() {
            if idx > 0 {
                lines.push(Line::plain(""));
            }
            lines.push(Line::from_spans(vec![Span::new(
                TokenClass::Verb,
                spec.usage(),
            )]));
            lines.push(Line::plain(format!("  {}", spec.summary)));
            for flag in spec.flags {
                let flag_text = if flag.value.is_some() {
                    format!("--{} <value>", flag.name)
                } else {
                    format!("--{}", flag.name)
                };
                lines.push(Line::from_spans(vec![
                    Span::plain("  "),
                    Span::new(TokenClass::Flag, flag_text),
                    Span::plain(format!(" — {}", flag.summary)),
                ]));
            }
        }
        Reply::ok(lines)
    }
}
