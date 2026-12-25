//! The tables of `ignite.toml` that say how each app's workers run on a machine (see "CLI mode"
//! in the design document).
//!
//! ```toml
//! # The program and the arguments every turn of the app gets.
//! [pool.cli.claude]
//! program = 'claude'
//! dialect = 'claude' # Optional when it matches the provider name.
//! args = ["--dangerously-skip-permissions"]
//! ```

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

/// `[pool.cli.<app>]`: the program every CLI turn of the app runs and the arguments it always
/// gets, before the ones each turn adds (model, effort, transcript, prompt).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CliProgram {
    /// The executable, looked up on `PATH` when it has no directory.
    pub program: String,
    #[serde(default)]
    pub args: Vec<String>,
    /// The adapter to use when the provider name differs from its CLI dialect.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dialect: Option<String>,
    /// A file required on this machine, absolute or relative to the user home.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub require_file: Option<String>,
    /// Variables every turn of the provider runs with, added to the daemon's own. A value that
    /// starts with `~/` is under the user's home. A provider that signs in to another account of
    /// the same service names that account's configuration directory here. The values are kept in
    /// run records, so none is a secret.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub env: BTreeMap<String, String>,
}

impl CliProgram {
    /// Whether this machine has the required regular file, if one is configured.
    pub fn requirements_met(&self, home: Option<&Path>) -> bool {
        self.require_file.as_ref().is_none_or(|file| {
            let path = Path::new(file);
            if path.is_absolute() {
                path.is_file()
            } else {
                home.is_some_and(|home| home.join(path).is_file())
            }
        })
    }

    /// The variables of [`CliProgram::env`], with `~/` replaced by the user's `home`.
    pub fn environment(&self, home: Option<&Path>) -> Vec<(String, String)> {
        self.env
            .iter()
            .map(|(name, value)| {
                let value = match (value.strip_prefix("~/"), home) {
                    (Some(rest), Some(home)) => home.join(rest).display().to_string(),
                    _ => value.clone(),
                };
                (name.clone(), value)
            })
            .collect()
    }

    /// The adapter name, defaulting to the provider's own name.
    pub fn dialect<'a>(&'a self, provider: &'a str) -> &'a str {
        self.dialect.as_deref().unwrap_or(provider)
    }
}

impl super::Config {
    /// The program and arguments of `app`'s CLI turns, if `[pool.cli.<app>]` declares them.
    pub fn cli_program(&self, app: &str) -> Option<&CliProgram> {
        self.pool.cli.get(app)
    }

    /// The adapter a provider uses, defaulting to the provider's name.
    #[must_use]
    pub fn cli_dialect<'a>(&'a self, provider: &'a str) -> &'a str {
        self.cli_program(provider)
            .map_or(provider, |program| program.dialect(provider))
    }

    /// The `[pool]` tables: nonempty model IDs and efforts, the CLI programs, and `[pool.cloud]`
    /// with the `[capabilities]` it names.
    pub(super) fn validate_pool(&self) -> Result<(), (String, String)> {
        let fail = |key: &str, message: &str| Err((key.to_owned(), message.to_owned()));
        for (app, table) in &self.pool.models {
            for (tier, id) in table {
                if id.trim().is_empty() {
                    return fail(&format!("pool.models.{app}.{tier}"), "must not be empty");
                }
            }
        }
        for (app, effort) in &self.pool.default_effort {
            if effort.trim().is_empty() {
                return fail(&format!("pool.default_effort.{app}"), "must not be empty");
            }
        }
        self.validate_cli()?;
        self.validate_capabilities()
    }

    /// Validates provider names, executable names, and CLI dialects.
    pub(super) fn validate_cli(&self) -> Result<(), (String, String)> {
        let fail = |key: String, message: &str| Err((key, message.to_owned()));
        for (app, program) in &self.pool.cli {
            // Provider names become part of session IDs and their on-disk folder names.
            if app.is_empty()
                || app.ends_with("-slot")
                || !app
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
            {
                return fail(
                    format!("pool.cli.{app}"),
                    "provider names use ASCII letters, digits, hyphens and underscores, and cannot end in -slot",
                );
            }
            if program.program.trim().is_empty() {
                return fail(format!("pool.cli.{app}.program"), "must not be empty");
            }
            if program
                .require_file
                .as_ref()
                .is_some_and(|file| file.trim().is_empty())
            {
                return fail(format!("pool.cli.{app}.require_file"), "must not be empty");
            }
            if program
                .env
                .keys()
                .any(|name| name.is_empty() || name.contains(['=', '\0']))
            {
                return fail(
                    format!("pool.cli.{app}.env"),
                    "variable names must not be empty or contain =",
                );
            }
            let dialect = program.dialect(app);
            if !crate::cli::dialects().any(|name| name == dialect) {
                return Err((
                    format!("pool.cli.{app}.dialect"),
                    format!(
                        "unknown CLI dialect {dialect:?}; choose {}",
                        crate::cli::dialects().collect::<Vec<_>>().join(", ")
                    ),
                ));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::config::{CliProgram, Config};

    /// The daemon's probe turns run in a folder of the Ignite home, outside any checkout, so an
    /// argument naming a file by a relative path is missing there: `claude` exited before its
    /// first line on every probe, and a `claude-api` hold for low credit could never end.
    #[test]
    fn no_repository_cli_argument_is_a_relative_path() {
        let text = crate::test_files::read_to_string("ignite.toml").unwrap();
        let config = Config::parse("ignite.toml", &text).unwrap();
        for (app, program) in &config.pool.cli {
            for arg in &program.args {
                let relative = arg.contains('/')
                    && !arg.starts_with(['/', '~', '{', '['])
                    && !arg.starts_with("--");
                assert!(
                    !relative,
                    "[pool.cli.{app}] argument {arg:?} is a relative path"
                );
            }
        }
    }

    #[test]
    fn a_program_runs_with_its_variables_and_the_home_filled_in() {
        let program: CliProgram = toml::from_str(
            "program = 'claude'\nenv = { CLAUDE_CONFIG_DIR = '~/.claude-b', OTHER = 'a~/b' }",
        )
        .unwrap();
        assert_eq!(
            program.environment(Some(std::path::Path::new("/home/me"))),
            [
                (
                    "CLAUDE_CONFIG_DIR".to_owned(),
                    "/home/me/.claude-b".to_owned()
                ),
                ("OTHER".to_owned(), "a~/b".to_owned()),
            ]
        );
    }
}
