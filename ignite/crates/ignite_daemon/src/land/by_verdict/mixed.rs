//! The refusal of a change that mixes Ignite's own source with other files, in verdict mode.

use std::path::Path;

use ignite_core::config::LandMode;
use ignite_core::protocol::client::{Exit, Reply};

use super::super::express::section_in;
use super::super::line;
use crate::checks::verbs::render;
use crate::server::Context;
use crate::update::scope::{Source, checks_dir, ignite_change};

/// Whether any of `files` is Ignite's own source (see [`ignite_change`]).
pub(in crate::land) fn touches_ignite(ctx: &Context, files: &[String]) -> bool {
    let checks = checks_dir(&ctx.config);
    files
        .iter()
        .any(|file| ignite_change(Source::ignite(&checks), file))
}

/// The refusal of a change that mixes Ignite's own source with files outside the `[express]
/// paths` of the `ignite.toml` in `tree`, in verdict mode; `None` for any other change, and for
/// every change in strict mode or with no `[express]` section. `changed` reads the change's
/// files, and is called only in verdict mode.
pub(crate) fn refuse_mixed(
    ctx: &Context,
    tree: &Path,
    changed: impl FnOnce() -> ignite_core::traits::Result<Vec<String>>,
) -> Option<Reply> {
    if ctx.config.land.mode != LandMode::Verdict {
        return None;
    }
    let express = section_in(tree, ctx.config.express.as_ref())?;
    let changed = changed().ok()?;
    if !touches_ignite(ctx, &changed) {
        return None;
    }
    let outside: Vec<&String> = changed
        .iter()
        .filter(|path| !express.covers(std::slice::from_ref(*path)))
        .collect();
    if outside.is_empty() {
        return None;
    }
    let mut lines = vec![line(
        "refused",
        "this change mixes Ignite's own source with other files",
    )];
    lines.extend(
        outside
            .iter()
            .take(10)
            .map(|path| line("", (*path).clone())),
    );
    if outside.len() > 10 {
        lines.push(line("", format!("and {} more", outside.len() - 10)));
    }
    lines.push(line(
        "next",
        "land the files under ignite/ and the other files as two tickets",
    ));
    Some(Reply::text(Exit::Usage, render(&lines)))
}
