//! Cloud providers that could keep more sessions open than there are tickets for: the cloud's part
//! of the dashboard's warning about idle capacity, as `dispatch_idle.rs` is the fleet machines'.
//!
//! A provider counts only while dispatch would start a session for it: hand-offs are not held, the
//! launcher reports, the provider is on with a share and has no usage hold on every model, and,
//! for the Claude accounts, the cloud is on. Automatic Codex dispatch does not depend on that
//! switch.

use std::collections::HashSet;

use rusqlite::Connection;

use ignite_core::config::CloudPool;
use ignite_core::dispatch::{ReadyTicket, label};
use ignite_core::fleet::FleetSettings;
use ignite_core::ids::TicketId;
use ignite_core::mix::{self, ProviderLoad};
use ignite_core::protocol::cloud::CloudProvider;
use ignite_core::protocol::hub::{ProviderOffer, Room};
use ignite_core::time::Timestamp;
use ignite_store::Result;
use ignite_store::hub::{capacity as reports, fleet, fleet_settings, rows};

use super::super::super::families::{self, routing::Routing};
use super::super::super::{adaptive, cloud_manual, mix as provider_mix, usage, view};
use super::{
    Hold, codex_eligible, codex_hold, count_account, count_provider, fleet_hold, local_first,
    open_sessions,
};

/// A cloud provider with room for more sessions than there are eligible tickets.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IdleCloud {
    /// `claude`, a further Claude account's name, or `codex`.
    pub provider: String,
    pub open: u32,
    pub limit: u32,
}

/// The cloud providers that could still start a session after every waiting ticket they can take
/// is handed out, or none while the launcher has been silent for `max_age_seconds`.
pub fn idle_cloud(
    conn: &Connection,
    now: Timestamp,
    max_age_seconds: f64,
) -> Result<Vec<IdleCloud>> {
    let routing = Routing::load(conn)?;
    let Some(cloud) = routing.cloud.as_ref().filter(|c| c.listener.is_some()) else {
        return Ok(Vec::new());
    };
    if fleet_hold(conn, now)? != Hold::None {
        return Ok(Vec::new());
    }
    let Some(launcher) = fleet::machines(conn)?.into_iter().find(|machine| {
        machine.name.eq_ignore_ascii_case(&cloud.launcher)
            && Timestamp::parse(&machine.last_seen)
                .is_ok_and(|seen| now.seconds_since(seen) <= max_age_seconds)
    }) else {
        return Ok(Vec::new());
    };
    let settings = fleet_settings::settings(conn)?;
    let policy = settings.cloud();
    let sessions = open_sessions(conn, now)?;
    let platforms = families::platforms(conn)?;
    let families = cloud.families(platforms.iter().map(|(name, p)| (name.as_str(), p)));

    let mut idle = Vec::new();
    let mut taken = HashSet::new();
    if policy.enabled {
        let mut offered: Option<Vec<ReadyTicket>> = None;
        for (provider, limit) in cloud.session_limits(&settings) {
            let open = count_account(&sessions, &provider);
            if open >= limit {
                continue;
            }
            let Some(account) =
                Account::usable(conn, &launcher, &settings, &provider, now, max_age_seconds)?
            else {
                continue;
            };
            if offered.is_none() {
                offered = Some(claude_offered(conn, now)?);
            }
            let eligible = offered
                .iter()
                .flatten()
                .filter(|ticket| account.takes(ticket, &routing, cloud, &families))
                .map(|ticket| &ticket.id);
            if !fills(eligible, limit - open, &mut taken) {
                idle.push(IdleCloud {
                    provider,
                    open,
                    limit,
                });
            }
        }
    }

    let codex = CloudProvider::Codex.as_str();
    let (open, limit) = (
        count_provider(&sessions, CloudProvider::Codex),
        policy.codex_sessions,
    );
    if open < limit
        && cloud.codex_driver().is_ok()
        && settings.provider(codex).takes_work()
        && codex_hold(conn, now)?.is_none()
    {
        let eligible = codex_eligible(conn, &settings, &routing, cloud, &families, now)?;
        if !fills(eligible.iter(), limit - open, &mut taken) {
            idle.push(IdleCloud {
                provider: codex.to_owned(),
                open,
                limit,
            });
        }
    }
    Ok(idle)
}

/// Hands up to `free` of the `eligible` tickets that no provider has `taken` yet to one provider,
/// and says whether they fill it.
fn fills<'a>(
    eligible: impl Iterator<Item = &'a TicketId>,
    free: u32,
    taken: &mut HashSet<TicketId>,
) -> bool {
    let mut left = free;
    for ticket in eligible {
        if left == 0 {
            break;
        }
        if taken.insert(ticket.clone()) {
            left -= 1;
        }
    }
    left == 0
}

/// The tickets the queue offers now that dispatch does not keep for local workers.
fn claude_offered(conn: &Connection, now: Timestamp) -> Result<Vec<ReadyTicket>> {
    let adaptive = adaptive::load(conn, now)?;
    let mut offered = Vec::new();
    for mut ticket in view::offered(conn, now)? {
        ticket.pins.refuse_cooling();
        if adaptive
            .blocked(&ticket, Some(ignite_core::config::Os::Linux), true)
            .is_none()
            && local_first(conn, &ticket, now)?.is_none()
        {
            offered.push(ticket);
        }
    }
    Ok(offered)
}

/// A Claude account whose settings and usage let it take tickets.
struct Account {
    offer: ProviderOffer,
    load: ProviderLoad,
}

impl Account {
    /// The account `provider`, or `None` when it is off, has no share, is held on every model, or
    /// the launcher reports that it cannot start it.
    fn usable(
        conn: &Connection,
        launcher: &rows::Machine,
        settings: &FleetSettings,
        provider: &str,
        now: Timestamp,
        max_age_seconds: f64,
    ) -> Result<Option<Self>> {
        let report = reports::for_machine(conn, &launcher.id, now)?
            .filter(|(at, _)| now.seconds_since(*at) <= max_age_seconds)
            .map(|(_, report)| report);
        let known = report
            .as_ref()
            .is_some_and(|report| report.providers.iter().any(|p| p.name == provider));
        let offer = report
            .as_ref()
            .map_or_default(provider_mix::offers)
            .into_iter()
            .find(|offer| offer.name == provider);
        let offer = match offer {
            Some(offer) => offer,
            None if known => return Ok(None),
            // The launcher starts sessions of an account it runs no local workers of.
            None => ProviderOffer {
                name: provider.to_owned(),
                tiers: ["high", "light", "opus", "sonnet"]
                    .map(str::to_owned)
                    .to_vec(),
                model_ids: std::collections::BTreeMap::new(),
                default_model: None,
            },
        };
        let load = ProviderLoad {
            name: provider.to_owned(),
            setting: settings.provider(provider),
            in_progress: 0,
            holds: usage::holds(conn, now)?
                .remove(provider)
                .unwrap_or_default(),
        };
        let room = Room {
            start: 1,
            providers: vec![offer.clone()],
            memory_pressed: false,
        };
        Ok(
            view::has_usable_provider(std::slice::from_ref(&load), &room)
                .then_some(Self { offer, load }),
        )
    }

    fn takes(
        &self,
        ticket: &ReadyTicket,
        routing: &Routing,
        cloud: &CloudPool,
        families: &[String],
    ) -> bool {
        mix::choose(
            std::slice::from_ref(&self.load),
            std::slice::from_ref(&self.offer),
            label(&ticket.labels, "tier:"),
            &ticket.pins,
        )
        .is_ok()
            && cloud_manual::ready_refusal(ticket, routing, cloud, families, &self.offer.name)
                .is_none()
    }
}
