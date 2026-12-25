//! The fake adapter can read the current stage and emit an exact report for each requested check.
use super::*;
impl ScriptLauncher {
    pub(super) fn discovery(&self, spec: &CommandSpec) -> String {
        if let Some((_, file)) = spec.env.iter().find(|(n, _)| n == "IGNITE_STAGE_HISTORY") {
            let signals: serde_json::Value =
                serde_json::from_slice(&fs::read(file).unwrap()).unwrap();
            assert!(signals["changed_paths"].is_array() && signals["required"].is_array());
            self.histories.lock().unwrap().push(signals.clone());
            if signals["failed_30d"]
                .as_array()
                .is_some_and(|failed| failed.iter().any(|name| name == "unit-nightly:small"))
            {
                *self.listing.lock().unwrap() = r#"{"check":"unit:small"}
{"check":"unit:small-other-seat","candidate_required":true}"#
                    .into();
            }
        }
        self.listing.lock().unwrap().clone()
    }

    pub(super) fn run_jsonl(&self, spec: &CommandSpec) -> bool {
        let mut hung = false;
        let file = spec
            .env
            .iter()
            .find(|(k, _)| k == adapters::RESULTS_ENV)
            .map(|(_, v)| PathBuf::from(v))
            .unwrap();
        let mut scripted = self.outcomes.lock().unwrap();
        let mut lines = String::new();
        for check in &spec.args[1..] {
            let next = scripted
                .get_mut(check)
                .and_then(VecDeque::pop_front)
                .unwrap_or(Some("pass"));
            if matches!(next, Some("harness" | "hung-harness")) {
                hung |= next == Some("hung-harness");
                let _ = writeln!(
                    lines,
                    "{}",
                    serde_json::json!({"check":check,"outcome":"fail","advisory":"harness","message":"adapter precondition mismatch"})
                );
            } else if next == Some("recorded") {
                let _ = writeln!(
                    lines,
                    "{}",
                    serde_json::json!({
                        "check": check, "outcome": "fail", "recorded": true,
                        "message": "over the limit"
                    })
                );
            } else if next == Some("hang") {
                hung = true;
            } else if next == Some("build-failed") {
                let _ = writeln!(
                    lines,
                    "{}",
                    serde_json::json!({
                        "check": check, "outcome": "incomplete",
                        "reason": "build-failed", "message": "no space left"
                    })
                );
            } else if next == Some("cannot-run") {
                let _ = writeln!(
                    lines,
                    "{{\"check\": \"{check}\", \"outcome\": \"incomplete\", \"reason\": \"cannot-run\", \"message\": \"no simulator\"}}"
                );
            } else if let Some(outcome) = next.and_then(|n| n.strip_prefix("unkeyed-")) {
                let _ = writeln!(
                    lines,
                    "{}",
                    serde_json::json!({"check": check, "outcome": outcome, "unkeyed": true})
                );
            } else if let Some(outcome) = next {
                let _ = writeln!(
                    lines,
                    "{{\"check\": \"{check}\", \"outcome\": \"{outcome}\", \"at\": \"src/a.py:3\"}}"
                );
            }
        }
        fs::write(file, lines).unwrap();
        hung
    }
}
