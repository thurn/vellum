//! Refreshes fleet Codex quota holds using the signed-in account on the cloud launcher.
//! A hold can suppress every worker turn that would otherwise report an early reset.

use std::io::{self, BufRead, BufReader, Read as _, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use ignite_core::cli::codex::read_account_usage;
use ignite_core::plan_usage::{is_monthly, parse_resets_at};
use ignite_core::time::Timestamp;
use ignite_os::{Native, proc::Processes as _};
use serde_json::{Value, json};

use super::{Health, percent, requirements_met};
use crate::cloud_launch::CloudLauncher;
use crate::server::Context;

const PROVIDER: &str = "codex";
const POLL_EVERY_S: f64 = 300.0;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(20);
const REPLY_BYTES: u64 = 1 << 20;

/// The fleet uses one Codex plan, so one daemon checks it. It uses the cloud launcher's local
/// Codex sign-in whether or not the fleet currently allows cloud sessions.
#[derive(Default)]
pub(crate) struct CodexQuota {
    last_attempt: Option<Timestamp>,
}

impl CodexQuota {
    pub(crate) fn for_launcher(health: &Health, ctx: &Context) -> Option<Self> {
        let program = ctx.config.cli_program(PROVIDER)?;
        (CloudLauncher::launches(&ctx.config, &health.host)
            && program.dialect(PROVIDER) == PROVIDER)
            .then(Self::default)
    }

    pub(crate) fn tick(&mut self, health: &Health, ctx: &Context) -> Result<(), String> {
        self.poll(health, ctx, read_limits)
    }

    fn poll(
        &mut self,
        health: &Health,
        ctx: &Context,
        read: impl FnOnce(&str, &Path) -> io::Result<Value>,
    ) -> Result<(), String> {
        let started = ctx.clock.now();
        let holds = crate::dispatchd::usage_holds(&health.pool, started);
        if !holds
            .get(PROVIDER)
            .is_some_and(|windows| windows.iter().any(|window| !is_monthly(&window.label)))
        {
            self.last_attempt = None;
            return Ok(());
        }
        if self
            .last_attempt
            .is_some_and(|last| started.seconds_since(last) < POLL_EVERY_S)
        {
            return Ok(());
        }
        let Some(program) = ctx.config.cli_program(PROVIDER) else {
            return Ok(());
        };
        if !requirements_met(ctx, PROVIDER) {
            return Ok(());
        }
        self.last_attempt = Some(started);
        let result = read(&program.program, &health.home.join("probe"))
            .map_err(|error| format!("Codex quota check failed: {error}"))?;
        let now = ctx.clock.now();
        let mut samples = read_account_usage(&result);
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
        // A worker can publish a newer reading during the request. Use the start time so the
        // hub keeps that worker's reading if it is newer.
        health
            .record_usage(ctx, PROVIDER, &samples, started)
            .map_err(|error| format!("Codex quota reading was not published: {error}"))
    }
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
#[path = "clid_codex_quota_tests.rs"]
mod tests;
