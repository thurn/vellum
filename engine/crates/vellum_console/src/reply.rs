//! Console output types: [`TokenClass`], [`Span`], [`Line`], and [`Reply`].

use serde::{Deserialize, Serialize};

/// Semantic highlight class for a span of console input or output.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TokenClass {
    /// A command verb or subverb.
    Verb,
    /// A fixed keyword, player name, zone name, or counter kind.
    Keyword,
    /// A numeric literal or checkpoint index.
    Number,
    /// An object reference (`Card`, `Card#2`, or `@42`).
    ObjectRef,
    /// A `--flag` option.
    Flag,
    /// A quoted string, card name, save name, or free text.
    String,
    /// An unknown verb, invalid flag, or argument that resolves to nothing.
    Error,
    /// Autosuggestion ghost text after the cursor.
    Ghost,
    /// Unstyled plain text, whitespace, or punctuation.
    Plain,
}

impl TokenClass {
    /// ANSI SGR escape prefix for terminal output, or empty for plain text.
    pub const fn ansi_prefix(self) -> &'static str {
        match self {
            Self::Verb => "\x1b[1;36m",
            Self::Keyword => "\x1b[34m",
            Self::Number => "\x1b[33m",
            Self::ObjectRef => "\x1b[32m",
            Self::Flag => "\x1b[35m",
            Self::String => "\x1b[36m",
            Self::Error => "\x1b[1;31m",
            Self::Ghost => "\x1b[90m",
            Self::Plain => "",
        }
    }
}

/// One styled run of text in a console [`Line`] or highlight result.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Span {
    pub class: TokenClass,
    pub text: String,
}

impl Span {
    /// Creates a span with the given token class and text.
    pub fn new(class: TokenClass, text: impl Into<String>) -> Self {
        Self {
            class,
            text: text.into(),
        }
    }

    /// Creates an unstyled plain span.
    pub fn plain(text: impl Into<String>) -> Self {
        Self::new(TokenClass::Plain, text)
    }

    /// Creates an error-styled span.
    pub fn error(text: impl Into<String>) -> Self {
        Self::new(TokenClass::Error, text)
    }
}

/// One line of styled console output.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Line {
    pub spans: Vec<Span>,
}

impl Line {
    /// Creates a line from a list of spans.
    pub fn from_spans(spans: Vec<Span>) -> Self {
        Self { spans }
    }

    /// Creates a line containing one plain span.
    pub fn plain(text: impl Into<String>) -> Self {
        Self {
            spans: vec![Span::plain(text)],
        }
    }

    /// Creates a line containing one error-styled span.
    pub fn error(text: impl Into<String>) -> Self {
        Self {
            spans: vec![Span::error(text)],
        }
    }

    /// Renders the line as unstyled plain text.
    pub fn to_plain_text(&self) -> String {
        let mut out = String::new();
        for span in &self.spans {
            out.push_str(&span.text);
        }
        out
    }

    /// Renders the line with ANSI color escape codes.
    pub fn to_ansi(&self) -> String {
        let mut out = String::new();
        for span in &self.spans {
            let prefix = span.class.ansi_prefix();
            if prefix.is_empty() {
                out.push_str(&span.text);
            } else {
                out.push_str(prefix);
                out.push_str(&span.text);
                out.push_str("\x1b[0m");
            }
        }
        out
    }
}

/// The structured result returned by every console command.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Reply {
    pub ok: bool,
    pub lines: Vec<Line>,
}

impl Reply {
    /// Creates a successful reply with the given lines.
    pub fn ok(lines: Vec<Line>) -> Self {
        Self { ok: true, lines }
    }

    /// Creates a successful reply with a single plain text line.
    pub fn ok_text(text: impl Into<String>) -> Self {
        Self::ok(vec![Line::plain(text)])
    }

    /// Creates a failed reply with a single error-styled line.
    pub fn err(text: impl Into<String>) -> Self {
        Self {
            ok: false,
            lines: vec![Line::error(text)],
        }
    }

    /// Standard stub reply for commands whose runner is not yet wired up.
    pub fn not_implemented() -> Self {
        Self::err("error: not implemented")
    }

    /// Renders all lines as newline-separated plain text.
    pub fn to_plain_text(&self) -> String {
        self.lines
            .iter()
            .map(Line::to_plain_text)
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Renders all lines as newline-separated ANSI-colored text.
    pub fn to_ansi(&self) -> String {
        self.lines
            .iter()
            .map(Line::to_ansi)
            .collect::<Vec<_>>()
            .join("\n")
    }
}
