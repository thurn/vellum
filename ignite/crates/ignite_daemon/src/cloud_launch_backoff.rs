//! Per-provider launch and pre-claim failure cooldowns for [`CloudLauncher`].
//!
//! When a cloud provider fails to launch a session (for example during a quota outage, a
//! provider outage or a rejected prewarm), the launcher backs off that provider exponentially
//! instead of reserving and returning tickets every 15-second round.
//!
//! Independently, when launched sessions exit or time out before trading their one-time code to
//! claim a ticket (for example because the cloud container image or environment is broken), the
//! launcher tracks consecutive pre-claim failures per provider, backs off exponentially, and
//! opens a circuit breaker after [`PRECLAIM_BREAKER_THRESHOLD`] failures without a claim. Each
//! provider tracks both cooldowns independently, so a broken Codex environment does not stall
//! Claude launches and vice versa. A successful launch clears launch-failure backoff, while only
//! a session that actually claims its ticket clears pre-claim backoff.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use ignite_core::protocol::cloud::CloudProvider;
use ignite_core::protocol::hub::{MachineFree, ProviderOffer, Room};
use ignite_core::time::Timestamp;

use super::{CloudLauncher, PROVIDER, State};

/// Exponential cooldowns after consecutive failed launches for one cloud provider:
/// 1m, 5m, 15m, 30m, 60m.
pub(super) const PROVIDER_BACKOFF_S: [f64; 5] = [60.0, 300.0, 900.0, 1_800.0, 3_600.0];

/// Exponential cooldowns after consecutive pre-claim failures for one cloud provider before the
/// circuit breaker opens: 2m, 5m, 15m.
pub(super) const PRECLAIM_BACKOFF_S: [f64; 3] = [120.0, 300.0, 900.0];

/// Consecutive pre-claim failures without a single claim that open the circuit breaker.
pub(super) const PRECLAIM_BREAKER_THRESHOLD: u32 = 4;

/// Cooldown while the pre-claim circuit breaker is open (one hour before probing again).
pub(super) const PRECLAIM_BREAKER_PAUSE_S: f64 = 3_600.0;

/// Maximum characters kept from the latest pre-claim failure reason for status notes.
const MAX_PRECLAIM_REASON_CHARS: usize = 200;

/// Launch failure backoff state for one cloud provider, saved in `cloud-launches.json`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct ProviderBackoff {
    pub(super) failures: u32,
    pub(super) retry_at: Timestamp,
}

/// Consecutive pre-claim failure backoff and circuit-breaker state for one cloud provider, saved
/// in `cloud-launches.json`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct PreclaimBackoff {
    pub(super) failures: u32,
    pub(super) retry_at: Timestamp,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) last_reason: Option<String>,
}

impl PreclaimBackoff {
    pub(super) fn breaker_open(&self) -> bool {
        self.failures >= PRECLAIM_BREAKER_THRESHOLD
    }
}

/// Whether `provider` already has an unclaimed launched session or pending submission in flight.
fn has_unclaimed_in_flight(state: &State, provider: &str) -> bool {
    state
        .sessions
        .iter()
        .any(|s| !s.claimed && s.provider() == provider)
        || (provider == CloudProvider::Codex.as_str() && !state.pending.is_empty())
}

/// Single-line bounded excerpt of a pre-claim failure reason for `ignite status`.
fn bounded_reason(reason: &str) -> Option<String> {
    let compact: String = reason.split_whitespace().collect::<Vec<_>>().join(" ");
    if compact.is_empty() {
        return None;
    }
    let mut chars = compact.chars();
    let excerpt: String = chars.by_ref().take(MAX_PRECLAIM_REASON_CHARS).collect();
    if chars.next().is_some() {
        Some(format!("{excerpt}..."))
    } else {
        Some(excerpt)
    }
}

impl CloudLauncher {
    /// Whether `provider` should be omitted from `ask()` because of launch backoff, pre-claim
    /// backoff/circuit-breaker pause, or an unclaimed half-open probe already in flight.
    fn provider_suppressed(&self, provider: &str, now: Timestamp) -> bool {
        let state = super::lock(&self.state);
        if state
            .provider_backoff
            .get(provider)
            .is_some_and(|backoff| backoff.retry_at > now)
        {
            return true;
        }
        state.preclaim_backoff.get(provider).is_some_and(|backoff| {
            backoff.retry_at > now || has_unclaimed_in_flight(&state, provider)
        })
    }

    /// Records a failed launch for `provider` and schedules the next retry with exponential
    /// backoff up to one hour.
    pub(super) fn record_provider_failure(&self, provider: &str) {
        let now = self.now();
        self.update(|state| {
            let entry =
                state
                    .provider_backoff
                    .entry(provider.to_owned())
                    .or_insert(ProviderBackoff {
                        failures: 0,
                        retry_at: now,
                    });
            entry.failures = entry.failures.saturating_add(1);
            let index =
                (entry.failures.saturating_sub(1) as usize).min(PROVIDER_BACKOFF_S.len() - 1);
            entry.retry_at = now.plus_seconds(PROVIDER_BACKOFF_S[index]);
        });
    }

    /// Clears `provider`'s launch failure backoff after a launch succeeds.
    pub(super) fn clear_provider_failure(&self, provider: &str) {
        let present = super::lock(&self.state)
            .provider_backoff
            .contains_key(provider);
        if present {
            self.update(|state| {
                state.provider_backoff.remove(provider);
            });
        }
    }

    /// Records a pre-claim session failure for `provider`, applying exponential backoff and
    /// opening the circuit breaker once [`PRECLAIM_BREAKER_THRESHOLD`] consecutive failures occur
    /// without a claim.
    pub(super) fn record_preclaim_failure(&self, provider: &str, reason: &str) {
        let now = self.now();
        let excerpt = bounded_reason(reason);
        let (failures, delay, breaker_open) = self.update(|state| {
            let entry =
                state
                    .preclaim_backoff
                    .entry(provider.to_owned())
                    .or_insert(PreclaimBackoff {
                        failures: 0,
                        retry_at: now,
                        last_reason: None,
                    });
            entry.failures = entry.failures.saturating_add(1);
            let delay = if entry.breaker_open() {
                PRECLAIM_BREAKER_PAUSE_S
            } else {
                let index =
                    (entry.failures.saturating_sub(1) as usize).min(PRECLAIM_BACKOFF_S.len() - 1);
                PRECLAIM_BACKOFF_S[index]
            };
            entry.retry_at = now.plus_seconds(delay);
            entry.last_reason = excerpt;
            (entry.failures, delay, entry.breaker_open())
        });
        if breaker_open {
            eprintln!(
                "ignite: {provider} pre-claim circuit breaker open after {failures} consecutive \
                 failures; pausing launches for {}s",
                delay as u64
            );
        } else {
            eprintln!(
                "ignite: {provider} pre-claim failure #{failures}; backing off launches for {}s",
                delay as u64
            );
        }
    }

    /// Clears `provider`'s pre-claim failure counter and circuit breaker after a session claims
    /// its ticket.
    pub(super) fn clear_preclaim_failure(&self, provider: &str) {
        let present = super::lock(&self.state)
            .preclaim_backoff
            .contains_key(provider);
        if present {
            self.update(|state| {
                state.preclaim_backoff.remove(provider);
            });
        }
    }

    /// Human-readable summary of every provider currently in launch backoff, pre-claim backoff,
    /// pre-claim circuit breaker pause, or awaiting a half-open pre-claim probe.
    /// Also says why Claude launches wait for a container (`cloud_launch_room.rs`).
    pub(super) fn active_backoff_summary(&self, now: Timestamp) -> Option<String> {
        let no_room = self.no_room(now);
        let state = super::lock(&self.state);
        let mut parts: Vec<String> = no_room.into_iter().collect();
        let launch_backoff = state
            .provider_backoff
            .iter()
            .filter(|(_, backoff)| backoff.retry_at > now)
            .map(|(provider, backoff)| {
                let remaining = backoff.retry_at.seconds_since(now).ceil().max(1.0) as u64;
                format!("{provider} in launch backoff ({remaining}s remaining)")
            });
        parts.extend(launch_backoff);
        for (provider, backoff) in &state.preclaim_backoff {
            let suffix = backoff
                .last_reason
                .as_deref()
                .map_or_else(String::new, |reason| format!("; last: {reason}"));
            if backoff.retry_at > now {
                let remaining = backoff.retry_at.seconds_since(now).ceil().max(1.0) as u64;
                if backoff.breaker_open() {
                    parts.push(format!(
                        "{provider} pre-claim circuit breaker open ({} consecutive failures, \
                         paused for {remaining}s{suffix})",
                        backoff.failures
                    ));
                } else {
                    parts.push(format!(
                        "{provider} in pre-claim backoff ({} consecutive failures, {remaining}s \
                         remaining{suffix})",
                        backoff.failures
                    ));
                }
            } else if has_unclaimed_in_flight(&state, provider) {
                parts.push(format!(
                    "{provider} awaiting pre-claim probe ({} consecutive failures)",
                    backoff.failures
                ));
            }
        }
        if parts.is_empty() {
            None
        } else {
            parts.sort();
            Some(parts.join("; "))
        }
    }

    /// Human-readable status note when every configured cloud provider is suppressed by backoff.
    pub(super) fn backoff_reason(&self, now: Timestamp) -> String {
        self.active_backoff_summary(now)
            .unwrap_or_else(|| "all cloud providers are in launch backoff".to_owned())
    }

    /// The cloud's ask: from this machine as itself (the hub checks its registration), for one
    /// ticket the provider's tiers can run. Providers in launch or pre-claim backoff are omitted.
    pub(super) fn ask(&self) -> MachineFree {
        let pool = &self.config.pool;
        let tiers: Vec<String> = pool
            .models
            .get(&self.provider)
            .map_or_else(Vec::new, |models| models.keys().cloned().collect());
        let offer = ProviderOffer {
            name: self.provider.clone(),
            model_ids: tiers
                .iter()
                .filter_map(|tier| Some((tier.clone(), pool.model_id(&self.provider, tier)?)))
                .collect(),
            tiers,
            default_model: crate::clid::health::default_model(&self.config, &self.provider),
        };
        let now = self.now();
        let mut providers = Vec::new();
        if !self.provider_suppressed(PROVIDER, now) && self.no_room(now).is_none() {
            providers.push(offer);
        }
        if self.codex.is_some()
            && self.cloud.codex_driver().is_ok()
            && !self.provider_suppressed(CloudProvider::Codex.as_str(), now)
        {
            providers.push(ProviderOffer {
                name: CloudProvider::Codex.as_str().to_owned(),
                tiers: Vec::new(),
                model_ids: BTreeMap::new(),
                default_model: None,
            });
        }
        MachineFree {
            machine: self.machine.clone(),
            os: self.os,
            idle_workers: Vec::new(),
            free_ticket_trees: 1,
            free_cores: 0.0,
            admit_cores: None,
            pressure: None,
            families: Vec::new(),
            name: None,
            justiciar_only: false,
            master_only: false,
            explain: true,
            room: Some(Room {
                start: 1,
                providers,
                memory_pressed: false,
            }),
            offers: None,
            cloud: true,
            refuse_paths: Vec::new(),
        }
    }
}
