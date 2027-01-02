//! Refreshes the fleet's plan usage from the signed-in account on the cloud launcher when no
//! worker's turn would. A hold can suppress every turn that would otherwise report an early
//! reset. A cloud session reports no usage, so an account whose workers all run in the cloud
//! would reach its limit unseen.

use std::io::{self, BufRead, BufReader, Read as _, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use ignite_core::cli::agy::Agy;
use ignite_core::cli::claude::Claude;
use ignite_core::cli::codex::read_account_usage;
use ignite_core::cli::{CliApp as _, UsageSample};
use ignite_core::plan_usage::{is_monthly, parse_resets_at};
use ignite_core::time::Timestamp;
use ignite_os::{Native, proc::Processes as _};
use serde_json::{Value, json};

use super::agy_usage::{USAGE_HANG_S, agy_siblings};
use super::{Health, PROBE_HANG_S, percent, probe_model, requirements_met};
use crate::cloud_launch::CloudLauncher;
use crate::server::Context;

const REQUEST_TIMEOUT: Duration = Duration::from_secs(20);
const REPLY_BYTES: u64 = 1 << 20;
/// Seconds between usage reads that start no turn and so cost nothing (`codex` and `agy`).
const READ_EVERY_S: f64 = 60.0;
/// Seconds between probe turns of a Claude account, each of which uses a little of its plan.
const TURN_EVERY_S: f64 = 300.0;

/// Each plan is shared across the fleet. Only the cloud launcher checks it, even when
/// cloud sessions are switched off. Each provider has its own timer and daemon loop.
pub(crate) struct Quota {
    provider: String,
    pub(crate) loop_name: String,
    pub(crate) stalls_after: Duration,
    interval_s: f64,
    last_attempt: Option<Timestamp>,
}

impl Quota {
    pub(crate) fn for_launcher(health: &Health, ctx: &Context, name: &str) -> Option<Self> {
        let program = ctx.config.cli_program(name)?;
        // A further provider of the Claude dialect is a plan of its own when its `env` selects
        // another account. One without it bills the same program some other way.
        let (interval_s, stalls_after) = match program.dialect(name) {
            "codex" if name == "codex" => (READ_EVERY_S, Duration::from_mins(2)),
            "claude" if name == "claude" || !program.env.is_empty() => {
                (TURN_EVERY_S, Duration::from_secs(PROBE_HANG_S + 60))
            }
            // One reading covers every provider of the executable, so only the first has a loop.
            "agy" if agy_siblings(&ctx.config, name).next() == Some(name) => {
                (READ_EVERY_S, Duration::from_secs(USAGE_HANG_S + 60))
            }
            _ => return None,
        };
        CloudLauncher::launches(&ctx.config, &health.host).then(|| Self {
            provider: name.to_owned(),
            loop_name: format!("ignite-{name}-quota"),
            stalls_after,
            interval_s,
            last_attempt: None,
        })
    }

    /// Codex and `agy` report usage without a turn, so refresh them even when idle. Claude
    /// needs a probe turn, which we reserve for holds and open cloud sessions.
    fn should_poll(&self, health: &Health, ctx: &Context, now: Timestamp, in_cloud: bool) -> bool {
        let enabled = |name: &str| {
            crate::fleet_notice::current(&health.pool)
                .and_then(|notice| notice.providers.get(name).copied())
                .unwrap_or_default()
                .enabled
        };
        if self.provider == "codex" {
            return enabled("codex");
        }
        if self.reads_agy(ctx) {
            return agy_siblings(&ctx.config, &self.provider).any(enabled);
        }
        in_cloud
            || crate::dispatchd::usage_holds(&health.pool, now)
                .get(&self.provider)
                .is_some_and(|windows| windows.iter().any(|window| !is_monthly(&window.label)))
    }

    fn reads_agy(&self, ctx: &Context) -> bool {
        ctx.config.cli_dialect(&self.provider) == Agy.name()
    }

    pub(crate) fn tick(
        &mut self,
        health: &Health,
        ctx: &Context,
        in_cloud: bool,
    ) -> Result<(), String> {
        self.poll(health, ctx, in_cloud, read_limits)
    }

    fn poll(
        &mut self,
        health: &Health,
        ctx: &Context,
        in_cloud: bool,
        read: impl FnOnce(&str, &Path) -> io::Result<Value>,
    ) -> Result<(), String> {
        let started = ctx.clock.now();
        if !self.should_poll(health, ctx, started, in_cloud) {
            self.last_attempt = None;
            return Ok(());
        }
        if self
            .last_attempt
            .is_some_and(|last| started.seconds_since(last) < self.interval_s)
        {
            return Ok(());
        }
        let Some(program) = ctx.config.cli_program(&self.provider) else {
            return Ok(());
        };
        if !requirements_met(ctx, &self.provider) {
            return Ok(());
        }
        self.last_attempt = Some(started);
        if self.reads_agy(ctx) {
            return health.refresh_agy_usage(ctx, &self.provider, started);
        }
        let samples = if self.provider == "codex" {
            let result = read(&program.program, &health.home.join("probe"))
                .map_err(|error| format!("Codex quota check failed: {error}"))?;
            codex_samples(&result, ctx.clock.now())
        } else {
            // The light tier can name a more expensive model than Haiku.
            let model = ctx
                .config
                .pool
                .models
                .get(&self.provider)
                .and_then(|models| models.get("haiku").cloned())
                .or_else(|| probe_model(&ctx.config, &self.provider));
            let turn = health
                .run_probe(ctx, &self.provider, &Claude, model)
                .map_err(|end| format!("{} quota check failed: {end:?}", self.provider))?;
            turn.events.usage
        };
        // A worker can publish a newer reading during the request. Use the start time so the
        // hub keeps that worker's reading if it is newer.
        health
            .record_usage(ctx, &self.provider, &samples, started)
            .map_err(|error| format!("{} quota reading was not published: {error}", self.provider))
    }
}

fn codex_samples(result: &Value, now: Timestamp) -> Vec<UsageSample> {
    let mut samples = read_account_usage(result);
    // At 100%, keep the existing sample. Replacing a confirmed limit with ordinary
    // usage could clear a hold when the provider's threshold is disabled. A fresh
    // window can show 0% before the account reports its next reset.
    samples.retain(|sample| {
        let used = percent(sample.utilization);
        match sample.resets_at.as_deref() {
            Some(reset) => used < 100.0 && parse_resets_at(reset).is_some_and(|at| at > now),
            None => used == 0.0,
        }
    });
    samples
}

fn read_limits(program: &str, cwd: &Path) -> io::Result<Value> {
    std::fs::create_dir_all(cwd)?;
    let mut group = Native.spawn_group(
        Command::new(program)
            .args(["app-server", "--listen", "stdio://"])
            .current_dir(cwd)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null()),
    )?;
    let stdin = group.child.stdin.take().expect("stdin is piped");
    let stdout = group.child.stdout.take().expect("stdout is piped");
    let (send, receive) = mpsc::channel();
    thread::spawn(move || {
        let _ = send.send(exchange(stdin, BufReader::new(stdout.take(REPLY_BYTES))));
    });
    let reply = receive.recv_timeout(REQUEST_TIMEOUT);
    let ended = Native.end_group(&mut group);
    let result = reply.map_err(io::Error::other)??;
    ended?;
    Ok(result)
}

fn exchange(mut input: impl Write, mut output: impl BufRead) -> io::Result<Value> {
    writeln!(
        input,
        "{}",
        json!({
            "id": 1,
            "method": "initialize",
            "params": {"clientInfo": {"name": "ignite-quota", "version": env!("CARGO_PKG_VERSION")}}
        })
    )?;
    read_reply(&mut output, 1)?;
    writeln!(input, "{}", json!({"method": "initialized"}))?;
    writeln!(
        input,
        "{}",
        json!({"id": 2, "method": "account/rateLimits/read"})
    )?;
    read_reply(&mut output, 2)
}

fn read_reply(output: &mut impl BufRead, id: u64) -> io::Result<Value> {
    for line in output.lines() {
        let Ok(mut message) = serde_json::from_str::<Value>(&line?) else {
            continue;
        };
        if message["id"].as_u64() != Some(id) || message.get("method").is_some() {
            continue;
        }
        if let Some(result) = message.get_mut("result") {
            return Ok(result.take());
        }
        return Err(io::Error::other("Codex app-server rejected the request"));
    }
    Err(io::Error::other("Codex app-server reply was missing"))
}

#[cfg(test)]
#[path = "clid_quota_tests.rs"]
mod tests;
