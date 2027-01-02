//! Reads `agy -p /usage --output-format json` after an Antigravity CLI turn or probe, and on
//! the cloud launcher's quota timer. Stores the resulting quota windows for every configured
//! `agy` provider that shares the same executable.

use ignite_core::cli::agy::{Agy, quota_group_for_model, read_usage};
use ignite_core::cli::{CliApp, UsageSample};
use ignite_core::config::Config;
use ignite_core::protocol::Class;
use ignite_core::time::Timestamp;
use ignite_core::traits::CommandSpec;

use super::{Health, default_model, percent};
use crate::server::Context;

/// Seconds `agy -p /usage --output-format json` may run before its supervisor ends it.
pub(super) const USAGE_HANG_S: u64 = 30;

impl Health {
    /// Runs `<program> -p /usage --output-format json` when `provider` uses the `agy` dialect,
    /// stores usage rows for `provider` (and any sibling `agy` provider sharing the same
    /// executable), and returns the samples recorded for `provider`.
    pub(super) fn record_agy_usage(&self, ctx: &Context, provider: &str) -> Vec<UsageSample> {
        if ctx.config.cli_dialect(provider) != Agy.name() {
            return Vec::new();
        }
        let Some(readings) = self.read_agy_usage(ctx, provider) else {
            return Vec::new();
        };
        let now = ctx.clock.now();
        let mut own = Vec::new();
        for (name, samples) in readings {
            if let Err(error) = self.record_usage(ctx, &name, &samples, now) {
                eprintln!("ignite: agy usage samples for {name} not stored: {error}");
            }
            if name == provider {
                own = samples;
            }
        }
        own
    }

    /// Reads the usage of every `agy` provider that shares `provider`'s executable, without a
    /// turn, and stores it dated `started`, so that a worker's newer reading wins.
    pub(super) fn refresh_agy_usage(
        &self,
        ctx: &Context,
        provider: &str,
        started: Timestamp,
    ) -> Result<(), String> {
        let readings = self
            .read_agy_usage(ctx, provider)
            .filter(|readings| readings.iter().any(|(_, samples)| !samples.is_empty()))
            .ok_or_else(|| format!("{provider} quota check reported no usage"))?;
        for (name, mut samples) in readings {
            // At 100%, keep the existing sample. Replacing a confirmed limit with ordinary
            // usage could clear a hold when the provider's threshold is disabled.
            samples.retain(|sample| percent(sample.utilization) < 100.0);
            self.record_usage(ctx, &name, &samples, started)
                .map_err(|error| format!("{name} quota reading was not published: {error}"))?;
        }
        Ok(())
    }

    /// Runs the usage command and returns the samples of each `agy` provider that shares
    /// `provider`'s executable, or `None` when the command fails.
    fn read_agy_usage(
        &self,
        ctx: &Context,
        provider: &str,
    ) -> Option<Vec<(String, Vec<UsageSample>)>> {
        let program = ctx.config.cli_program(provider)?;
        let cwd = self.home.join("probe");
        std::fs::create_dir_all(&cwd).ok()?;
        // The command uses almost no CPU, so like a probe turn it does not wait for cores that
        // builds hold.
        let launcher = self.probe_launcher.as_ref().unwrap_or(&ctx.launcher);
        let result = launcher.run(&CommandSpec {
            args: vec![
                program.program.clone(),
                "-p".to_owned(),
                "/usage".to_owned(),
                "--output-format".to_owned(),
                "json".to_owned(),
            ],
            cwd,
            env: crate::clid::browser::no_browser_env(&self.home),
            class: Class::Agent,
            cores: 0,
            resources: Vec::new(),
            grows: false,
            tree: None,
            ticket: None,
            hang_limit_s: Some(USAGE_HANG_S),
            reserve: None,
        });
        if result.hung || result.exit != Some(0) {
            return None;
        }
        let output = std::fs::read_to_string(&result.output).unwrap_or_default();
        Some(
            agy_siblings(&ctx.config, provider)
                .map(|name| {
                    let model = default_model(&ctx.config, name).unwrap_or_default();
                    let samples = read_usage(&output, quota_group_for_model(&model));
                    (name.to_owned(), samples)
                })
                .collect(),
        )
    }
}

/// The `agy` providers that run the same executable as `provider`, itself included, in name
/// order. One usage reading covers them all.
pub(super) fn agy_siblings<'a>(
    config: &'a Config,
    provider: &str,
) -> impl Iterator<Item = &'a str> {
    let program = config.cli_program(provider).map(|own| own.program.as_str());
    config
        .pool
        .cli
        .iter()
        .filter(move |(name, other)| {
            other.dialect(name) == Agy.name() && Some(other.program.as_str()) == program
        })
        .map(|(name, _)| name.as_str())
}
