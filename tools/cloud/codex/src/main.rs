//! Bridges Ignite's launcher to the version-pinned native Codex Cloud client.

use std::collections::{BTreeMap, HashSet};
use std::error::Error;
use std::io::{self, Read};

use codex_cloud_client::{
    AddUserMessageRequest, AdmissionOutcome, Client, CommandExecutionSource, Credentials,
    EnvironmentSelection, HistoryQuery, ItemStatus, ItemSummary, ListItemsRequest,
    ListTurnsRequest, MutationError, SubmissionMode, TurnFailure, TurnStatus, TurnSummary,
    UserMessageInput,
};
use codex_http_client::{HttpClientFactory, OutboundProxyPolicy};
use codex_login::{AuthCredentialsStoreMode, AuthManager, AuthRouteConfig};
use serde::Deserialize;
use serde_json::{Value, json};

const ORIGIN: &str = "https://codex-cloud-backend.chatgpt.com";
const PROTOCOL: u32 = 1;
const CLIENT_VERSION: &str = "0.173.0";
const MAX_REQUEST_BYTES: u64 = 1 << 20;
const COMPLETED_SUMMARY_LIMIT: usize = 500;

#[derive(Deserialize)]
struct WireRequest {
    protocol: u32,
    client: String,
}

#[derive(Deserialize)]
struct Prewarm {
    environment: String,
    model: String,
}

#[derive(Deserialize)]
struct Submit {
    thread: String,
    message: String,
    text: String,
    /// Add the message to the running turn, if there is one. Without it, the service refuses a
    /// message to a thread whose turn is running.
    #[serde(default)]
    steer: bool,
}

impl Submit {
    fn mode(&self) -> SubmissionMode {
        if self.steer {
            SubmissionMode::Steer
        } else {
            SubmissionMode::StartIfIdle
        }
    }
}

#[derive(Deserialize)]
struct Status {
    thread: String,
    message: Option<String>,
}

async fn connect() -> Result<Client, Box<dyn Error>> {
    let home = codex_utils_home_dir::find_codex_home()?;
    let factory = HttpClientFactory::new(OutboundProxyPolicy::RespectSystemProxy);
    let manager = AuthManager::shared(
        home.into_path_buf(),
        false,
        AuthCredentialsStoreMode::Auto,
        None,
        None,
        Default::default(),
        AuthRouteConfig::from_http_client_factory(factory),
    )
    .await;
    let (auth, factory) = manager
        .auth_with_http_client_factory()
        .await
        .filter(|(auth, _)| auth.is_chatgpt_auth() && !auth.is_fedramp_account())
        .ok_or("sign in to Codex with a ChatGPT account on the launcher")?;
    let account = auth
        .get_account_id()
        .ok_or("select a ChatGPT account in Codex")?;
    let credentials = Credentials::new(&auth.get_token()?, &account)?;
    Ok(Client::new(&factory, ORIGIN, credentials)?)
}

/// Resolve a saved environment name on the launcher's selected account. Stable IDs can be
/// configured directly for installations with duplicate names.
async fn saved_environment(client: &Client, selection: String) -> Result<String, Box<dyn Error>> {
    if selection
        .rsplit('~')
        .next()
        .is_some_and(|id| id.starts_with("asenvcfg_"))
    {
        return Ok(selection);
    }
    let environments = client.list_saved_environments().await?;
    let mut matches = environments
        .into_iter()
        .filter(|entry| entry.name == selection);
    let matching = matches
        .next()
        .ok_or_else(|| format!("no saved Codex Cloud environment named {selection}"))?;
    if matches.any(|entry| entry.id != matching.id) {
        return Err(
            format!("multiple environments named {selection}; configure a saved ID").into(),
        );
    }
    Ok(matching.id)
}

/// Check user message IDs without reading or printing their text. The server allocates and
/// deduplicates these IDs independently of the turn ID.
async fn was_admitted(
    client: &Client,
    thread: &str,
    message: &str,
) -> Result<bool, Box<dyn Error>> {
    let mut request = ListItemsRequest {
        thread_id: thread.to_owned(),
        turn_id: None,
        page: HistoryQuery {
            limit: Some(100),
            ..HistoryQuery::default()
        },
    };
    let mut seen = HashSet::new();
    loop {
        let page = client.list_items(&request).await?;
        if page.data.iter().any(|item| {
            matches!(&item.summary, Some(ItemSummary::UserMessage { client_id: Some(id), .. }) if id == message)
        }) {
            return Ok(true);
        }
        let Some(cursor) = page.next_cursor else {
            return Ok(false);
        };
        if !seen.insert(cursor.clone()) {
            return Err("Codex repeated a history page".into());
        }
        request.page.cursor = Some(cursor);
    }
}

async fn status(client: &Client, request: Status) -> Result<Value, Box<dyn Error>> {
    let page = client
        .list_turns(&ListTurnsRequest {
            thread_id: request.thread.clone(),
            page: HistoryQuery {
                limit: Some(1),
                ..HistoryQuery::default()
            },
        })
        .await?;
    let latest_turn = page.data.first().map(|turn| &turn.summary);
    let items = if let Some(summary) = latest_turn.filter(|s| {
        matches!(
            s.status,
            TurnStatus::Completed | TurnStatus::Failed | TurnStatus::Interrupted
        )
    }) {
        client
            .list_items(&ListItemsRequest {
                thread_id: request.thread.clone(),
                turn_id: Some(summary.id.clone()),
                page: HistoryQuery {
                    limit: Some(30),
                    ..HistoryQuery::default()
                },
            })
            .await
            .ok()
    } else {
        None
    };
    let summaries = items
        .iter()
        .flat_map(|page| &page.data)
        .filter_map(|item| item.summary.as_ref());
    let turn = turn_status(latest_turn, summaries)?;
    let admitted = match request.message {
        Some(message) => Some(was_admitted(client, &request.thread, &message).await?),
        None => None,
    };
    Ok(json!({"turn": turn, "admitted": admitted}))
}

/// Native turn timing is available even when the history has no visible agent output.
fn turn_status<'a>(
    summary: Option<&TurnSummary>,
    items: impl IntoIterator<Item = &'a ItemSummary>,
) -> Result<Value, Box<dyn Error>> {
    let Some(summary) = summary else {
        return Ok(json!({"state": "idle"}));
    };
    let mut turn = match summary.status {
        TurnStatus::Completed => {
            let mut completed = json!({"state": "completed"});
            if let Some(text) = completed_summary(items) {
                completed["summary"] = json!(text);
            }
            completed
        }
        TurnStatus::InProgress => json!({"state": "running"}),
        TurnStatus::Interrupted | TurnStatus::Failed => json!({
            "state": "failed",
            "reason": turn_failure_reason(summary, tool_activity(items)),
        }),
        TurnStatus::Unknown(_) => return Err("Codex returned an unknown turn state".into()),
    };
    turn["id"] = json!(summary.id);
    turn["started_at_s"] = json!(summary.started_at);
    turn["completed_at_s"] = json!(summary.completed_at);
    turn["duration_ms"] = json!(summary.duration_ms);
    Ok(turn)
}

/// Service errors may echo user input or credentials. Report only a fixed diagnostic.
fn turn_failure_reason(summary: &TurnSummary, activity: Option<&str>) -> String {
    let state = if summary.status == TurnStatus::Interrupted {
        "turn interrupted"
    } else {
        "turn failed in Codex Cloud"
    };
    let cause = turn_failure_diagnosis(summary.error.as_ref());
    match activity {
        Some(activity) => format!("{state} ({cause}, {activity})"),
        None => format!("{state} ({cause})"),
    }
}

fn turn_failure_diagnosis(error: Option<&TurnFailure>) -> &'static str {
    let Some(error) = error else {
        return "no provider error details";
    };
    let details = [
        error.message.as_str(),
        error.additional_details.as_deref().unwrap_or_default(),
    ];
    if details.iter().all(|detail| detail.trim().is_empty()) {
        return "no provider error details";
    }
    let details = details.map(str::to_ascii_lowercase);
    let diagnoses: &[(&[&str], &str)] = &[
        (&["rate limit", "rate_limit_exceeded"], "rate limit reached"),
        (
            &[
                "context length",
                "context window exceeded",
                "context_length_exceeded",
            ],
            "context limit exceeded",
        ),
        (&["out of memory", "oomkilled"], "worker ran out of memory"),
        (&["deadline exceeded", "timed out"], "turn timed out"),
        (
            &[
                "environment failed to start",
                "could not start the environment",
            ],
            "worker environment failed to start",
        ),
    ];
    diagnoses
        .iter()
        .find_map(|(phrases, cause)| {
            details
                .iter()
                .any(|detail| phrases.iter().any(|phrase| detail.contains(*phrase)))
                .then_some(*cause)
        })
        .unwrap_or("unclassified provider error")
}

/// History can be unavailable or incomplete. Report only observed tool activity.
fn tool_activity<'a>(items: impl IntoIterator<Item = &'a ItemSummary>) -> Option<&'static str> {
    let mut started = None;
    for item in items {
        let status = match item {
            ItemSummary::CommandExecution(command)
                if command.source != CommandExecutionSource::UserShell =>
            {
                command.status
            }
            ItemSummary::FileChange { status, .. } => *status,
            _ => continue,
        };
        match status {
            ItemStatus::Completed | ItemStatus::Failed => return Some("tool completed"),
            ItemStatus::InProgress => started = Some("tool started"),
            ItemStatus::Declined | ItemStatus::Unknown(_) => (),
        }
    }
    started
}

/// Native history is available even before the worker claims and can report to Ignite.
async fn progress(client: &Client, thread: String) -> Result<Value, Box<dyn Error>> {
    let page = client
        .list_items(&ListItemsRequest {
            thread_id: thread,
            turn_id: None,
            page: HistoryQuery {
                limit: Some(30),
                ..HistoryQuery::default()
            },
        })
        .await?;
    let mut item_counts = BTreeMap::new();
    for item in &page.data {
        let kind = match &item.summary {
            Some(ItemSummary::UserMessage { .. }) => "user_message",
            Some(ItemSummary::AgentMessage { .. }) => "agent_message",
            Some(ItemSummary::Reasoning { .. }) => "reasoning",
            Some(ItemSummary::CommandExecution(_)) => "command",
            Some(ItemSummary::FileChange { .. }) => "file_change",
            None => "other",
        };
        *item_counts.entry(kind).or_insert(0) += 1;
    }
    let lines = page.data.iter().rev().filter_map(|item| {
        let detail = match item.summary.as_ref()? {
            ItemSummary::AgentMessage { text, .. } => json!({"message": excerpt(text, 6000)}),
            ItemSummary::CommandExecution(command) => json!({
                "command": excerpt(&command.command, 600),
                "output": command.aggregated_output.as_deref().map(|out| excerpt(out, 2500)),
                "setup": command.aggregated_output.as_deref().and_then(last_setup_stage),
                "status": format!("{:?}", command.status),
                "exit": command.exit_code,
                "milliseconds": command.duration_ms,
            }),
            _ => return None,
        };
        Some(json!({"turn": item.turn_id, "started_at_ms": item.started_at_ms, "detail": detail}))
    }).collect::<Vec<_>>();
    Ok(json!({
        "progress": lines,
        "recent_items": {
            "counts": item_counts,
            "last_started_at_ms": page.data.iter().filter_map(|item| item.started_at_ms).max(),
            "last_completed_at_ms": page.data.iter().filter_map(|item| item.completed_at_ms).max(),
        }
    }))
}

/// Retain the most recent setup milestone even when the command output excerpt cuts it off.
/// Only fixed stage names and an elapsed time enter this field.
fn last_setup_stage(output: &str) -> Option<Value> {
    output.lines().rev().find_map(|line| {
        let step = line
            .strip_prefix("worker_setup: completed ")
            .or_else(|| line.strip_prefix("setup_codex: completed "))?;
        let (stage, elapsed) = step.split_once(" (+")?;
        if !matches!(
            stage,
            "local-source"
                | "scratch-checkout"
                | "prerequisites"
                | "rust-and-cargo"
                | "install-toolchain"
                | "fetch-cargo"
                | "build-tools"
                | "reference-engines"
                | "count-preflight"
                | "ignite-lookup"
                | "ignite-build"
                | "ignite-install"
                | "environment-ready"
                | "worker-ready"
        ) {
            return None;
        }
        let seconds = elapsed.strip_suffix("s)")?.parse::<u64>().ok()?;
        Some(json!({"stage": stage, "seconds": seconds}))
    })
}

/// Pick a bounded, scrubbed summary from a completed turn's items (ordered newest first).
fn completed_summary<'a>(summaries: impl IntoIterator<Item = &'a ItemSummary>) -> Option<String> {
    let mut command_fallback = None;
    for summary in summaries {
        match summary {
            ItemSummary::AgentMessage { text, .. } => {
                let trimmed = text.trim();
                if !trimmed.is_empty() {
                    return Some(excerpt(trimmed, COMPLETED_SUMMARY_LIMIT));
                }
            }
            ItemSummary::CommandExecution(command) if command_fallback.is_none() => {
                let output = command
                    .aggregated_output
                    .as_deref()
                    .map(str::trim)
                    .filter(|out| !out.is_empty());
                let non_zero = command.exit_code.filter(|&code| code != 0);
                command_fallback = match (output, non_zero) {
                    (Some(out), Some(code)) => Some(format!("exit {code}: {out}")),
                    (Some(out), None) => Some(out.to_owned()),
                    (None, Some(code)) => Some(format!("exit {code}: {}", command.command.trim())),
                    (None, None) => None,
                };
            }
            _ => {}
        }
    }
    command_fallback.map(|text| excerpt(&text, COMPLETED_SUMMARY_LIMIT))
}

/// Keep Ignite's launch code and work credentials out of operator output.
fn excerpt(text: &str, limit: usize) -> String {
    let mut redacted = String::new();
    let mut rest = text;
    while let Some((offset, prefix)) = ["igcc_", "igcw_", "igcr_"]
        .iter()
        .filter_map(|prefix| rest.find(prefix).map(|offset| (offset, prefix)))
        .min_by_key(|(offset, _)| *offset)
    {
        let start = offset + prefix.len();
        redacted.push_str(&rest[..start]);
        let secret_len = rest[start..]
            .bytes()
            .take_while(u8::is_ascii_hexdigit)
            .count();
        if secret_len > 0 {
            redacted.push_str("[redacted]");
        }
        rest = &rest[start + secret_len..];
    }
    redacted.push_str(rest);
    redacted.chars().take(limit).collect()
}

async fn submit(client: &Client, request: Submit) -> Value {
    let mode = request.mode();
    let result = client
        .add_user_message(&AddUserMessageRequest {
            thread_id: request.thread,
            client_user_message_id: request.message,
            input: vec![UserMessageInput::Text {
                text: request.text,
                text_elements: Vec::new(),
            }],
            turn_trigger: None,
            model: None,
            effort: None,
            service_tier: None,
            mode,
            shared_access: false,
        })
        .await;
    match result {
        Ok(admission) => json!({"admission": match admission.outcome {
            AdmissionOutcome::Started(_) => "started",
            AdmissionOutcome::Steered(_) => "steered",
            AdmissionOutcome::Duplicate { .. } => "duplicate",
            AdmissionOutcome::Queued { .. } => "queued",
        }}),
        Err(MutationError::InvalidRequest) => {
            json!({"error": "invalid submission", "outcome": "rejected"})
        }
        Err(error) => json!({"error": error.to_string(), "outcome": "unknown"}),
    }
}

async fn call(operation: &str) -> Result<Value, Box<dyn Error>> {
    let request = if operation == "environments" {
        Vec::new()
    } else {
        let mut input = Vec::new();
        io::stdin()
            .take(MAX_REQUEST_BYTES + 1)
            .read_to_end(&mut input)?;
        if input.len() as u64 > MAX_REQUEST_BYTES {
            return Err("adapter request exceeds 1 MiB".into());
        }
        let version: WireRequest = parse(&input)?;
        if version.protocol != PROTOCOL || version.client != CLIENT_VERSION {
            return Err("unsupported adapter protocol or client version".into());
        }
        input
    };
    let client = connect().await?;
    match operation {
        "prewarm" => {
            let Prewarm { environment, model } = parse(&request)?;
            let activation = client
                .prewarm_thread(
                    Some(model.clone()),
                    None,
                    Some(EnvironmentSelection::Saved(
                        saved_environment(&client, environment).await?,
                    )),
                )
                .await?;
            if activation.model != model {
                return Err(format!(
                    "Codex selected model {}, expected {model}",
                    activation.model
                )
                .into());
            }
            Ok(json!({"thread": activation.thread.id, "model": activation.model}))
        }
        "submit" => Ok(submit(&client, parse(&request)?).await),
        "status" => status(&client, parse(&request)?).await,
        "progress" => progress(&client, parse::<Status>(&request)?.thread).await,
        "environments" => Ok(
            json!({"environments": client.list_saved_environments().await?
            .into_iter().map(|entry| json!({"id": entry.id, "name": entry.name})).collect::<Vec<_>>() }),
        ),
        _ => Err("expected prewarm, submit, status, progress, or environments".into()),
    }
}

fn parse<T: serde::de::DeserializeOwned>(data: &[u8]) -> Result<T, Box<dyn Error>> {
    serde_json::from_slice(data).map_err(|_| "invalid adapter request".into())
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> std::process::ExitCode {
    let operation = std::env::args().nth(1).unwrap_or_default();
    let mut reply = call(&operation)
        .await
        .unwrap_or_else(|error| json!({"error": error.to_string()}));
    let ok = reply.get("error").is_none();
    reply["ok"] = json!(ok);
    reply["protocol"] = json!(PROTOCOL);
    reply["client"] = json!(CLIENT_VERSION);
    println!("{reply}");
    if ok {
        std::process::ExitCode::SUCCESS
    } else {
        std::process::ExitCode::FAILURE
    }
}

#[cfg(test)]
mod tests {
    use codex_cloud_client::{
        CommandExecutionSource, CommandSummary, ItemStatus, ItemSummary, TurnFailure,
    };

    use super::{
        SubmissionMode, Submit, TurnStatus, TurnSummary, completed_summary, excerpt,
        last_setup_stage, parse, turn_status,
    };

    #[test]
    fn only_a_request_that_asks_for_it_steers_a_running_turn() {
        let prompt: Submit = parse(br#"{"thread":"t","message":"m","text":"x"}"#).unwrap();
        assert!(matches!(prompt.mode(), SubmissionMode::StartIfIdle));
        let tell: Submit =
            parse(br#"{"thread":"t","message":"m","text":"x","steer":true}"#).unwrap();
        assert!(matches!(tell.mode(), SubmissionMode::Steer));
    }

    fn command_item(command: &str, output: Option<&str>, exit_code: Option<i64>) -> ItemSummary {
        ItemSummary::CommandExecution(CommandSummary {
            id: "cmd-1".to_owned(),
            command: command.to_owned(),
            cwd: "/workspace".to_owned(),
            actions: Vec::new(),
            source: CommandExecutionSource::Agent,
            aggregated_output: output.map(str::to_owned),
            duration_ms: Some(10),
            exit_code,
            status: ItemStatus::Completed,
        })
    }

    fn agent_item(text: &str) -> ItemSummary {
        ItemSummary::AgentMessage {
            id: "msg-1".to_owned(),
            text: text.to_owned(),
            phase: None,
            questions: None,
        }
    }

    #[test]
    fn codes_and_tokens_are_scrubbed_before_truncating() {
        let text = "run igcc_01234; write igcw_ABCD and igcr_ffee, see igcc_";
        assert_eq!(excerpt(text, 16), "run igcc_[redact");
        assert_eq!(
            excerpt(text, 100),
            "run igcc_[redacted]; write igcw_[redacted] and igcr_[redacted], see igcc_"
        );
    }

    #[test]
    fn progress_keeps_the_last_setup_milestone_beyond_the_output_excerpt() {
        let output = format!(
            "worker_setup: completed scratch-checkout (+10s)\n{}\n\
             setup_codex: completed rust-and-cargo (+600s)\n\
             setup_codex: completed igcc_deadbeef (+601s)\n\
             setup_codex: completed ignite-install (+602s) igcw_deadbeef",
            "x".repeat(2500)
        );
        assert_eq!(
            last_setup_stage(&output),
            Some(serde_json::json!({"stage": "rust-and-cargo", "seconds": 600}))
        );
    }

    #[test]
    fn progress_distinguishes_toolchain_cargo_count_and_ignite_install_steps() {
        for (stage, seconds) in [
            ("install-toolchain", 200),
            ("fetch-cargo", 600),
            ("count-preflight", 610),
            ("ignite-lookup", 615),
            ("ignite-build", 725),
        ] {
            let output = format!("setup_codex: completed {stage} (+{seconds}s)");
            assert_eq!(
                last_setup_stage(&output),
                Some(serde_json::json!({"stage": stage, "seconds": seconds}))
            );
        }
    }

    fn failed_turn(error: Option<TurnFailure>) -> TurnSummary {
        TurnSummary {
            id: "turn-1".to_owned(),
            status: TurnStatus::Failed,
            started_at: Some(123),
            completed_at: Some(125),
            duration_ms: Some(2_000),
            error,
        }
    }

    #[test]
    fn failed_turn_status_exposes_only_fixed_provider_diagnostics() {
        let cases = [
            (None, "no provider error details"),
            (Some(("", Some("  "))), "no provider error details"),
            (
                Some((
                    "could not start using igcc_deadbeef",
                    Some("private workspace path"),
                )),
                "unclassified provider error",
            ),
            (
                Some(("private message", Some("rate_limit_exceeded for igcw_1234"))),
                "rate limit reached",
            ),
        ];
        for (error, cause) in cases {
            let summary = failed_turn(error.map(|(message, additional_details)| TurnFailure {
                message: message.to_owned(),
                additional_details: additional_details.map(str::to_owned),
            }));
            let status = turn_status(Some(&summary), []).unwrap();
            assert_eq!(
                status,
                serde_json::json!({
                    "id": "turn-1",
                    "state": "failed",
                    "started_at_s": 123,
                    "completed_at_s": 125,
                    "duration_ms": 2_000,
                    "reason": format!("turn failed in Codex Cloud ({cause})"),
                })
            );
        }
    }

    #[test]
    fn failed_turn_status_reports_observed_tool_activity_without_item_content() {
        let summary = failed_turn(None);
        let message = agent_item("private agent text");
        let mut running = command_item("private command", Some("private output"), None);
        let ItemSummary::CommandExecution(command) = &mut running else {
            unreachable!();
        };
        command.status = ItemStatus::InProgress;
        let patch = ItemSummary::FileChange {
            id: "private patch".to_owned(),
            changes: Vec::new(),
            status: ItemStatus::Failed,
        };
        for (items, expected) in [
            (
                &[&message][..],
                "turn failed in Codex Cloud (no provider error details)",
            ),
            (
                &[&message, &running][..],
                "turn failed in Codex Cloud (no provider error details, tool started)",
            ),
            (
                &[&running, &patch][..],
                "turn failed in Codex Cloud (no provider error details, tool completed)",
            ),
        ] {
            let status = turn_status(Some(&summary), items.iter().copied()).unwrap();
            assert_eq!(status["reason"], expected);
            assert!(!status.to_string().contains("private"));
        }
    }

    #[test]
    fn completed_summary_prefers_latest_non_empty_agent_message_and_scrubs_secrets() {
        let items = [
            agent_item("   \n  "),
            command_item("cargo test", Some("test failed"), Some(1)),
            agent_item(&format!(
                "  finished with igcc_deadbeef and igcw_1234 {}",
                "x".repeat(600)
            )),
            agent_item("older message"),
        ];
        let summary = completed_summary(&items).unwrap();
        assert_eq!(summary.chars().count(), 500);
        assert!(summary.starts_with("finished with igcc_[redacted] and igcw_[redacted] "));
        assert!(!summary.contains("deadbeef"));
        assert!(!summary.contains("1234"));
    }

    #[test]
    fn completed_summary_falls_back_to_latest_command_output_or_nonzero_exit() {
        let with_output = [
            command_item("true", None, Some(0)),
            command_item("ignite run", Some("  missing igcr_cafe01  "), Some(2)),
            command_item("echo hi", Some("older output"), Some(0)),
        ];
        assert_eq!(
            completed_summary(&with_output).as_deref(),
            Some("exit 2: missing igcr_[redacted]")
        );

        let without_output = [command_item("ignite run igcc_abcd", None, Some(127))];
        assert_eq!(
            completed_summary(&without_output).as_deref(),
            Some("exit 127: ignite run igcc_[redacted]")
        );

        let empty = [command_item("true", Some("   "), Some(0))];
        assert_eq!(completed_summary(&empty), None);
    }
}
