//! The Claude accounts cloud sessions run in. Each account has a launcher of its own, whose login,
//! environment, routines, backoff and container count are the account's alone, so one account that
//! is full or held does not stop another. The hub's shares and usage holds divide the tickets
//! between them, as they do between any providers.

use ignite_core::config::{CloudPool, Config};
use ignite_core::protocol::cloud::DEFAULT_TIER;
use ignite_core::traits::{Error, Result};

use super::{CloudLauncher, LOOP, PROVIDER, STATE_FILE, WakeOutcome, lock};

/// The settings of `provider`'s sessions, or `None` when it is not a configured account.
pub(super) fn settings(config: &Config, provider: &str) -> Option<CloudPool> {
    let cloud = config.pool.cloud.as_ref()?;
    if provider == PROVIDER {
        Some(cloud.clone())
    } else {
        cloud.for_account(provider)
    }
}

/// The file in the Ignite home that holds the sessions followed for `provider`. A session can be
/// sent messages only by its own account, so each account's launcher keeps its own.
pub(super) fn state_file(provider: &str) -> String {
    if provider == PROVIDER {
        STATE_FILE.to_owned()
    } else {
        format!("cloud-launches-{provider}.json")
    }
}

impl CloudLauncher {
    /// Keep the account separate from the provider shared by all Claude launchers.
    pub(super) fn silence_reason(&self, session: &super::Followed, reason: String) -> String {
        let Some(wake) = session.woken_at else {
            return reason;
        };
        let account = if session.session.is_codex_thread() {
            session.provider()
        } else {
            &self.provider
        };
        if session.wake_outcome == Some(WakeOutcome::Limited) {
            return format!(
                "After 30 silent minutes the {account} account refused the wake at {wake} because its usage limit was reached. No progress followed for another 30 minutes."
            );
        }
        if session.wake_outcome == Some(WakeOutcome::Running) {
            return format!(
                "The running {account} turn declined the wake at {wake} after 30 silent minutes. No progress followed for another 30 minutes."
            );
        }
        let action = match session.wake_outcome {
            Some(WakeOutcome::Delivered) => "sent",
            _ => "attempted",
        };
        format!("{reason}. The launcher {action} the wake on {account} at {wake}.")
    }

    /// The providers whose accounts cloud sessions start in: `claude`, then each of
    /// `[pool.cloud.accounts]`.
    pub fn providers(config: &Config) -> Vec<String> {
        let accounts = config.pool.cloud.iter().flat_map(|c| c.accounts.keys());
        std::iter::once(PROVIDER.to_owned())
            .chain(accounts.cloned())
            .collect()
    }

    /// Whether this launcher starts sessions in `provider`'s account and follows an open one.
    pub fn follows_sessions_of(&self, provider: &str) -> bool {
        self.provider == provider && !lock(&self.state).sessions.is_empty()
    }

    /// The name this launcher's loop registers under.
    pub fn loop_name(&self) -> String {
        if self.provider == PROVIDER {
            LOOP.to_owned()
        } else {
            format!("{LOOP}-{}", self.provider)
        }
    }

    /// The tier's name in the hub's routines. A routine belongs to the account that created it.
    pub(super) fn routine_key(&self, tier: &str) -> String {
        if self.provider == PROVIDER {
            tier.to_owned()
        } else {
            format!("{}.{tier}", self.provider)
        }
    }

    /// Why the account can start no session on this machine, or `None` when it can. The hub holds
    /// each account to its limit of open sessions.
    pub(super) fn account_refusal(&self) -> Option<String> {
        let cloud = self.config.pool.cloud.as_ref()?;
        cloud.accounts.get(&self.provider)?;
        let program = self.config.cli_program(&self.provider)?;
        let home = ignite_core::config::home_dir(|name| std::env::var_os(name));
        (!program.requirements_met(home.as_deref())).then(|| {
            format!(
                "{} is not set up on this machine: {} is missing",
                self.provider,
                program.require_file.as_deref().unwrap_or_default()
            )
        })
    }

    /// The model a session of `tier` runs: the tier's model, or the provider's default for a
    /// ticket with no tier.
    pub(super) fn session_model(&self, tier: &str) -> Option<String> {
        let provider = &self.provider;
        self.config.pool.model_id(provider, tier).or_else(|| {
            (tier == DEFAULT_TIER)
                .then(|| crate::clid::health::default_model(&self.config, provider))
                .flatten()
        })
    }

    /// The model of the short turns that start sessions.
    pub(super) fn launch_model(&self) -> Result<String> {
        let (provider, tier) = (&self.provider, &self.cloud.launch_tier);
        self.config.pool.model_id(provider, tier).ok_or_else(|| {
            Error::Invalid(format!("[pool.models.{provider}] has no model for {tier}"))
        })
    }
}
