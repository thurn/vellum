//! The names of the lints and compiler errors in what failed checks said, which the record of a
//! refused landing keeps (see `records::refusal`), so that a later look can see which kinds
//! still refuse landings. It reads rustc's diagnostics, as text.

use std::collections::BTreeSet;

use ignite_core::protocol::hub::LandRefusal;

/// The lints and error codes that `output` reports, sorted, each once, at most
/// [`LandRefusal::MOST`].
pub(super) fn lint_names<'a>(output: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    let mut names = BTreeSet::new();
    for text in output {
        for line in text.lines().map(str::trim) {
            names.extend(error_code(line));
            names.extend(named_lint(line));
        }
    }
    names.into_iter().take(LandRefusal::MOST).collect()
}

/// `E0308` of `error[E0308]: mismatched types`.
fn error_code(line: &str) -> Option<String> {
    let (code, _) = line.strip_prefix("error[")?.split_once(']')?;
    (code.starts_with('E')).then(|| code.to_owned())
}

/// The lint that a diagnostic's note or link names: the link of a lint's help page, the
/// attribute that set its level (`#[warn(unused_imports)]`), or the flag that did
/// (`` `-D clippy::needless-return` ``).
fn named_lint(line: &str) -> Option<String> {
    if let Some((_, anchor)) = line.split_once("rust-clippy/")
        && let Some((_, name)) = anchor.split_once("index.html#")
    {
        return Some(format!("clippy::{}", word(name)?));
    }
    for level in ["`#[warn(", "`#[deny(", "`#[forbid("] {
        if let Some((_, rest)) = line.split_once(level) {
            return word(rest);
        }
    }
    let (_, flag) = line.split_once("`-D ")?;
    let name = word(flag)?.replace('-', "_");
    // `-D warnings` denies every lint, so it names none.
    (name != "warnings").then_some(name)
}

/// The lint's name at the start of `text`.
fn word(text: &str) -> Option<String> {
    let end = text
        .find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | ':')))
        .unwrap_or(text.len());
    (end > 0).then(|| text[..end].to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lints_and_compiler_errors_are_named_once_each() {
        let clippy = "warning: unneeded `return` statement\n  = help: for further information \
                      visit https://rust-lang.github.io/rust-clippy/rust-1.98.0/index.html\
                      #needless_return\n  = note: `#[warn(clippy::needless_return)]` on by default";
        let denied = "error: unused variable: `a`\n  = note: `-D unused-variables` implied by \
                      `-D warnings`";
        let broken = "error[E0308]: mismatched types\n --> src/lib.rs:2:5";

        assert_eq!(
            lint_names([clippy, denied, broken, "assertion failed"]),
            ["E0308", "clippy::needless_return", "unused_variables"]
        );
    }
}
