//! Per-provider launch failure cooldown for [`CloudLauncher`].
//!
//! When a cloud provider fails to launch a session (for example during a quota outage, a
//! provider outage or a rejected prewarm), the launcher backs off that provider exponentially
//! instead of reserving and returning tickets every 15-second round. Each provider backs off
//! independently so a Codex outage does not stall Claude launches and vice versa, and a
//! successful launch clears the provider's backoff.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use ignite_core::protocol::cloud::CloudProvider;
use ignite_core::protocol::hub::{MachineFree, ProviderOffer, Room};
use ignite_core::time::Timestamp;

use super::{CloudLauncher, PROVIDER};

/// Exponential cooldowns after consecutive failed launches for one cloud provider:
/// 1m, 5m, 15m, 30m, 60m.
pub(super) const PROVIDER_BACKOFF_S: [f64; 5] = [60.0, 300.0, 900.0, 1_800.0, 3_600.0];

/// Launch failure backoff state for one cloud provider, saved in `cloud-launches.json`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct ProviderBackoff {
    pub(super) failures: u32,
    pub(super) retry_at: Timestamp,
}

impl CloudLauncher {
    /// Whether `provider` is currently in launch failure cooldown at `now`.
    pub(super) fn provider_in_backoff(&self, provider: &str, now: Timestamp) -> bool {
        super::lock(&self.state)
            .provider_backoff
            .get(provider)
            .is_some_and(|backoff| backoff.retry_at > now)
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

    /// Human-readable status note when every configured cloud provider is in launch backoff.
    pub(super) fn backoff_reason(&self, now: Timestamp) -> String {
        let state = super::lock(&self.state);
        let mut parts: Vec<String> = state
            .provider_backoff
            .iter()
            .filter(|(_, backoff)| backoff.retry_at > now)
            .map(|(provider, backoff)| {
                let remaining = backoff.retry_at.seconds_since(now).ceil().max(1.0) as u64;
                format!("{provider} in launch backoff ({remaining}s remaining)")
            })
            .collect();
        if parts.is_empty() {
            "all cloud providers are in launch backoff".to_owned()
        } else {
            parts.sort();
            parts.join("; ")
        }
    }

    /// The cloud's ask: from this machine as itself (the hub checks its registration), for one
    /// ticket the provider's tiers can run. Providers in launch backoff are omitted.
    pub(super) fn ask(&self) -> MachineFree {
        let pool = &self.config.pool;
        let tiers: Vec<String> = pool
            .models
            .get(PROVIDER)
            .map_or_else(Vec::new, |models| models.keys().cloned().collect());
        let offer = ProviderOffer {
            name: PROVIDER.to_owned(),
            model_ids: tiers
                .iter()
                .filter_map(|tier| Some((tier.clone(), pool.model_id(PROVIDER, tier)?)))
                .collect(),
            tiers,
            default_model: crate::clid::health::default_model(&self.config, PROVIDER),
        };
        let now = self.now();
        let mut providers = Vec::new();
        if !self.provider_in_backoff(PROVIDER, now) {
            providers.push(offer);
        }
        if self.codex.is_some()
            && self.cloud.codex_driver().is_ok()
            && !self.provider_in_backoff(CloudProvider::Codex.as_str(), now)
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
