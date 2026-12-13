//! The landing gate keeps its original verdict key until the operator enables the new limits.

use serde::{Deserialize, Serialize};

/// The landing gate's values. Only a commit changes them.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Gate {
    /// Expected failures per billion instructions above which a check runs at the gate.
    pub threshold: f64,
    /// Seconds of running checks that the checks chosen by score may spend per landing, at the
    /// rate `land`-class check commands achieve (see [`crate::budget`]). Builds are not counted.
    #[serde(default = "default_gate_seconds")]
    pub seconds: f64,
    /// Optional checks may use only mandatory builds or products held at their exact inputs.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub zero_extra_builds: bool,
    /// Stream a confirmed failure and cancel the other queued gate work.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub stream_fail_fast: bool,
    /// Enforce family shares after the gate and candidate prerequisites are live.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub family_shares: bool,
    /// CPU minutes for builds, listings and checks together when the build limit is active.
    #[serde(default = "default_minutes", skip_serializing_if = "standard_minutes")]
    pub total_cpu_minutes: u64,
}

impl Gate {
    pub fn streaming(&self) -> bool {
        self.zero_extra_builds && self.stream_fail_fast
    }
}

fn default_gate_seconds() -> f64 {
    60.0
}

fn default_minutes() -> u64 {
    12
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn standard_minutes(minutes: &u64) -> bool {
    *minutes == default_minutes()
}

impl super::Config {
    pub fn family_shares(&self) -> bool {
        self.gate.family_shares
            && self.gate.zero_extra_builds
            && self.effective_candidate().is_some()
    }

    /// Apply the same protections when a prerequisite is unavailable as on a manual rollback.
    pub fn restore_legacy_gate(&mut self) {
        self.gate.zero_extra_builds = false;
        for name in &self.rules.rollback_protected {
            if !self.rules.protected.contains(name) {
                self.rules.protected.push(name.clone());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_gate_keys_survive_an_opt_in_and_rollback() {
        let old = r#"{"threshold":0.004,"seconds":60.0}"#;
        let mut gate: Gate = serde_json::from_str(old).unwrap();
        assert_eq!(gate.total_cpu_minutes, 12);
        assert!(!gate.zero_extra_builds);
        assert_eq!(serde_json::to_string(&gate).unwrap(), old);
        assert!(!gate.streaming());
        gate.stream_fail_fast = true;
        assert!(!gate.streaming());
        gate.zero_extra_builds = true;
        assert!(gate.streaming());
        gate.stream_fail_fast = false;
        assert!(!gate.streaming());
        assert_ne!(serde_json::to_string(&gate).unwrap(), old);
        gate.zero_extra_builds = false;
        assert_eq!(serde_json::to_string(&gate).unwrap(), old);
    }
}
