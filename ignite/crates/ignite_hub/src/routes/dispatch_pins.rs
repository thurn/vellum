//! Pin and model label resolution for dispatch, including the fallback for work holding master
//! back and for finished work pinned to a machine that cannot land it.

use std::collections::{BTreeMap, HashMap, HashSet};

use rusqlite::Connection;
use serde_json::Value;

use ignite_core::config::Os;
use ignite_core::dispatch::{RequiredFamily, SavedWork, label};
use ignite_core::fleet::{FleetSettings, MachineState};
use ignite_core::ids::{MachineId, SessionId, TicketId};
use ignite_core::machine_speed::LANDING_FASTER_BY;
use ignite_core::pins::Pins;
use ignite_core::plan_usage::{Hold, model_for_tier};
use ignite_core::protocol::cloud::CloudProvider;
use ignite_core::protocol::hub::{MachineFree, ProviderOffer};
use ignite_core::protocol::tickets::{REVERTED_KEY, Ticket};
use ignite_core::time::Timestamp;
use ignite_store::Result;
use ignite_store::hub::{
    capacity, fleet, fleet_settings, machine_asks, machine_speeds, pins, provider_usage, tickets,
};

use super::super::families::routing::Routing;
use super::super::mix as dispatch_mix;
use crate::routes::dispatch::CLOUD_MACHINE;
use crate::upkeep::filing::{FILERS_KEY, UPKEEP, strings};

/// A blocker pinned to a machine can run elsewhere after half an hour of silence.
const FALLBACK_SECONDS: f64 = 30.0 * 60.0;

/// Give the original worker ten minutes to resume the transcript. The machine may still be
/// reporting when no suitable worker can start, for example when the provider is on a usage hold.
const BUSY_FALLBACK_SECONDS: f64 = 10.0 * 60.0;

/// Resolve inherited pins and the temporary routing to a culprit's transcript.
/// When `exclusion_bypass` is `Some`, the ticket owns an active release train's
/// `exclusion_conflict`, so any inherited `provider:` or `machine:` pin that no active unheld
/// worker can serve is dropped while ticket-level pins and `needs_os` stay intact.
pub(super) fn effective(
    conn: &Connection,
    ticket: &Ticket,
    heard: &HashSet<String>,
    now: Timestamp,
    exclusions: &[String],
    exclusion_bypass: Option<(&Routing, Option<&MachineFree>)>,
) -> Result<Pins> {
    if let Some(affinity) = crate::upkeep::culprit_affinity::affinity(ticket)
        && ticket.labels.contains(&affinity.machine_label)
        && let Some(machine) = affinity.machine_label.strip_prefix("machine:")
    {
        let reverted = ticket.metadata.contains_key(REVERTED_KEY);
        let temporary_label =
            (reverted && affinity.added_label).then_some(affinity.machine_label.as_str());
        let mut pins = pins::of_excluding(conn, ticket.id.as_str(), temporary_label)?;
        pins.excluded.extend_from_slice(exclusions);
        pins.refused = super::super::releasing::content_refusals(ticket);
        let live = heard.contains(&machine.to_ascii_lowercase())
            && (!(ticket.fallback || reverted)
                || now.seconds_since(ready_since(conn, ticket)?) < BUSY_FALLBACK_SECONDS);
        if reverted {
            if live
                && pins.admits_machine(machine)
                && pins.admits_provider(&affinity.landing.provider)
            {
                pins.machine = Some(machine.to_owned());
                pins.provider = Some(affinity.landing.provider);
            } else if let Some((routing, asker)) = exclusion_bypass {
                bypass_unservable_inherited_exclusion_pins(
                    conn, ticket, &mut pins, heard, routing, asker, now,
                )?;
            }
            return Ok(pins);
        }
        if live
            && !pins.excludes_provider(&affinity.landing.provider)
            && !pins.refused_by(&affinity.landing.provider)
        {
            pins.machine = Some(machine.to_owned());
            pins.provider = Some(affinity.landing.provider);
        } else {
            // The machine is silent, or busy past `BUSY_FALLBACK_SECONDS` while `master` waits.
            // The transcript stays on the original machine. Any fallback worker starts fresh.
            pins.machine = None;
            if let Some((routing, asker)) = exclusion_bypass {
                bypass_unservable_inherited_exclusion_pins(
                    conn, ticket, &mut pins, heard, routing, asker, now,
                )?;
            }
        }
        return Ok(pins);
    }
    let mut pins = pins::of(conn, ticket.id.as_str())?;
    pins.excluded.extend_from_slice(exclusions);
    pins.refused = super::super::releasing::content_refusals(ticket);
    if ticket.fallback
        && let Some(name) = pins.machine.as_deref()
        && !name.eq_ignore_ascii_case(CLOUD_MACHINE)
        && !heard.contains(&name.to_ascii_lowercase())
        && !pinned_by_hand(conn, ticket, name)?
    {
        pins.machine = None;
    }
    if let Some((routing, asker)) = exclusion_bypass {
        bypass_unservable_inherited_exclusion_pins(
            conn, ticket, &mut pins, heard, routing, asker, now,
        )?;
    }
    // The session that last held the ticket continues it, as a culprit's worker does, while its
    // machine reports and for ten minutes after the ticket became ready again.
    if let Some(holder) = crate::upkeep::last_holder::of(ticket)
        && heard.contains(&holder.name)
        && pins.admits_machine(&holder.name)
        && pins.admits_provider(&holder.provider)
        && now.seconds_since(ready_since(conn, ticket)?) < BUSY_FALLBACK_SECONDS
    {
        pins.machine = Some(holder.name);
        pins.provider = Some(holder.provider);
    }
    Ok(pins)
}

/// Whether a worker or a person, rather than the ticket's automatic filers or upkeep, added the
/// ticket's own `machine:<name>` label: a decision about where its work has to run, which
/// `fallback` must not undo.
///
/// Seen on 2026-12-16: upkeep filed a justiciar ticket to restore the linux checks of one check
/// family, with `fallback` and no machine pin. Its first worker found that only cygnus, which was set
/// `off` and unreachable, could do the work, added `machine:cygnus` and released it. Because
/// cygnus was silent, `fallback` dropped that pin, and dispatch gave the ticket to jarvis one
/// minute later and to multivac after that, each through the build slot it keeps free for work
/// holding `master` back. Each worker could only find cygnus unreachable again and release it.
/// `fallback` exists so that a pin the filing added, to the machine where the fault was seen, does
/// not strand a blocker when that machine goes silent. A pin added later by hand stays, so the
/// ticket waits, unoffered, until its machine reports again. The filers' own rule for a reopened
/// ticket, which keeps a manual machine pin, reads the history the same way.
fn pinned_by_hand(conn: &Connection, ticket: &Ticket, machine: &str) -> Result<bool> {
    let label = ignite_core::pins::machine_label(machine);
    if !ticket
        .labels
        .iter()
        .any(|own| own.eq_ignore_ascii_case(&label))
    {
        return Ok(false);
    }
    let mut automatic = strings(&ticket.metadata, FILERS_KEY);
    if automatic.is_empty() {
        automatic.push(ticket.created_by.clone());
    }
    automatic.push(UPKEEP.actor.to_owned());
    let has = |labels: &Value| {
        labels.as_array().is_some_and(|labels| {
            labels
                .iter()
                .filter_map(Value::as_str)
                .any(|own| own.eq_ignore_ascii_case(&label))
        })
    };
    Ok(tickets::history(conn, ticket.id.as_str())?
        .iter()
        .filter(|row| !automatic.contains(&row.actor))
        .filter_map(|row| row.change.get("labels").and_then(Value::as_array))
        .any(|pair| pair.len() == 2 && !has(&pair[0]) && has(&pair[1])))
}

/// The session to name in a reservation of each ready ticket that `machine` (its name) may
/// continue, by ticket, with the session's provider: the ticket's last holder, while
/// [`effective`] pins the ticket to that holder's machine and provider. A reverted ticket or a
/// regression that has a culprit's transcript to resume is left to the culprit hand-off, and a
/// session that holds a ticket or a reservation now cannot take another.
pub(super) fn continuations(
    conn: &Connection,
    ready: &[ignite_core::dispatch::ReadyTicket],
    machine: &str,
) -> Result<HashMap<TicketId, (SessionId, String)>> {
    let mut found = HashMap::new();
    for candidate in ready {
        if !candidate
            .pins
            .machine
            .as_deref()
            .is_some_and(|pin| pin.eq_ignore_ascii_case(machine))
        {
            continue;
        }
        let Some(ticket) = tickets::load(conn, candidate.id.as_str())? else {
            continue;
        };
        let Some(holder) = crate::upkeep::last_holder::of(&ticket) else {
            continue;
        };
        let pinned = candidate.pins.provider.as_deref() == Some(holder.provider.as_str())
            && holder.name.eq_ignore_ascii_case(machine);
        if !pinned || crate::upkeep::culprit_affinity::affinity(&ticket).is_some() {
            continue;
        }
        let busy: bool = conn.query_row(
            "SELECT EXISTS (SELECT 1 FROM tickets WHERE assignee = ?1 AND status = 'in_progress')
                 OR EXISTS (SELECT 1 FROM reservations WHERE session = ?1)",
            [holder.session.as_str()],
            |row| row.get(0),
        )?;
        if !busy {
            found.insert(candidate.id.clone(), (holder.session, holder.provider));
        }
    }
    Ok(found)
}

/// Seen on 2026-12-02: a ladder measurement and its commit were finished by 2026-12-01 12:53Z on
/// cygnus, the machine its `machine:cygnus` label pins it to. Its landing gates there (speed
/// 0.09 of jarvis) stalled twice. The operator set cygnus to `checks-only` at 22:04Z and it
/// stopped reporting at 00:46Z, yet the ticket waited, ready and unclaimed, for more than 13
/// hours while jarvis and multivac had idle workers, because the pin bound it to cygnus alone.
/// A physical machine pin says where a ticket's work has to run. Landing finished work needs only
/// the saved branch, the operating system the ticket requires (`needs_os`) and the check families
/// its files need, which dispatch matches separately. So when `saved` is
/// [`SavedWork::Finished`], a pin to a physical machine outside `landers` is dropped and any
/// machine that fits the rest may land the branch. `machine:cloud` is kept: `"cloud"` is not a
/// registered physical machine, so `landers` never contains it, and a cloud pin binds the ticket
/// (including its landing attribution) to cloud sessions.
pub(super) fn free_finished_landing(pins: &mut Pins, saved: SavedWork, landers: &HashSet<String>) {
    if saved == SavedWork::Finished
        && pins.machine.as_ref().is_some_and(|name| {
            !name.eq_ignore_ascii_case(CLOUD_MACHINE)
                && !landers.contains(&name.to_ascii_lowercase())
        })
    {
        pins.machine = None;
    }
}

/// The names, in lower case, of the machines that can land finished work pinned to them: heard
/// from in the last [`FALLBACK_SECONDS`], `active` rather than `checks-only` or `off`, and no
/// more than [`LANDING_FASTER_BY`] times slower than the fastest such machine, the same ratio at
/// which `POST /landing/move` moves a running landing.
pub(super) fn landers(conn: &Connection, heard: &HashSet<String>) -> Result<HashSet<String>> {
    let settings = fleet_settings::settings(conn)?;
    let speeds = machine_speeds::speeds(conn, &settings)?;
    let able: Vec<(String, f64)> = fleet::machines(conn)?
        .into_iter()
        .filter(|machine| {
            heard.contains(&machine.name.to_ascii_lowercase())
                && settings.machine(&machine.name).state == MachineState::Active
        })
        .map(|machine| {
            let speed = machine_speeds::of(&speeds, &machine.name).value();
            (machine.name.to_ascii_lowercase(), speed)
        })
        .collect();
    let fastest = able.iter().map(|(_, speed)| *speed).fold(0.0, f64::max);
    Ok(able
        .into_iter()
        .filter(|(_, speed)| speed * LANDING_FASTER_BY >= fastest)
        .map(|(name, _)| name)
        .collect())
}

/// The providers that `reservations` (from provider to label) keep from `ticket`, each with
/// its label: those reserved for a label that the ticket neither has nor inherits.
pub(in crate::routes::dispatch) fn reserved_against(
    conn: &Connection,
    ticket: &str,
    reservations: &BTreeMap<String, String>,
) -> Result<Vec<(String, String)>> {
    if reservations.is_empty() {
        return Ok(Vec::new());
    }
    let labels = pins::lineage_labels(conn, ticket)?;
    Ok(reservations
        .iter()
        .filter(|(_, label)| !labels.contains(*label))
        .map(|(provider, label)| (provider.clone(), label.clone()))
        .collect())
}

/// Adds the `tier:` and `effort:` labels `ticket` inherits from its nearest ancestor with one,
/// for each kind it has no label of its own. Every check of a ready ticket's tier (which worker
/// runs its model, which provider's table has it) then reads the tier the worker will use.
pub(super) fn add_inherited_model_labels(conn: &Connection, ticket: &mut Ticket) -> Result<()> {
    pins::model_labels(conn, ticket.id.as_str())?.add_missing_to(&mut ticket.labels);
    Ok(())
}

/// When the ticket last became ready for a new worker, or when it was created: the last time it
/// was released, became open, lost its assignee or was reverted.
///
/// Seen on 2026-12-09: a justiciar ticket's landing was reverted at 22:58:43Z, which pinned it to
/// cygnus, the machine holding the transcript. Jarvis claimed it two minutes later and started a
/// fresh session, and cygnus resumed the transcript for the same work six minutes after that.
/// The revert took the ticket from a worker, setting it open and unassigned, but left its claim
/// time in place. Only a cleared claim time and the reopening of a closed ticket counted here
/// then, so the ten minutes were measured from a release at 20:56Z and had long run out.
pub(super) fn ready_since(conn: &Connection, ticket: &Ticket) -> Result<Timestamp> {
    let released: Option<String> = conn.query_row(
        &format!(
            "SELECT max(at) FROM history WHERE ticket = ?1 \
             AND (json_type(change, '$.claimed_at[1]') = 'null' \
                  OR json_extract(change, '$.status[1]') = 'open' \
                  OR json_type(change, '$.assignee[1]') = 'null' \
                  OR json_type(change, '$.metadata[1].{REVERTED_KEY}') = 'object')"
        ),
        [ticket.id.as_str()],
        |row| row.get(0),
    )?;
    Ok(released
        .and_then(|at| at.parse::<Timestamp>().ok())
        .map_or(ticket.created_at, |at| at.max(ticket.created_at)))
}

/// Each registered machine's operating system and the check families it last reported, by its
/// name in lower case. An empty family list means every family its system supports.
pub(super) fn machine_capabilities(
    conn: &Connection,
) -> Result<HashMap<String, (Os, Vec<String>)>> {
    Ok(fleet::machines(conn)?
        .into_iter()
        .filter_map(|machine| {
            let os = [Os::Macos, Os::Windows, Os::Linux]
                .into_iter()
                .find(|os| os.as_str() == machine.os)?;
            let families = serde_json::from_str(&machine.families).unwrap_or_default();
            Some((machine.name.to_ascii_lowercase(), (os, families)))
        })
        .collect())
}

/// Seen on 2026-12-04: TZ4VD, which adds multivac's calibration to the count gate, waited ready
/// for 196 hours while multivac handed off other tickets every hour. It is pinned to multivac
/// and names `count-gate.toml`, an input of the `counts` family, which only a machine with a
/// calibration runs and reports. So the ticket required a family its only machine would report
/// once the ticket landed. A ticket pinned to a machine can run nowhere else, so, like the
/// families its system never runs, a family the machine does not report (`runs`, empty for
/// every family) is left to tip verification rather than required. A regression ticket keeps
/// its families, because its fix has to pass the checks that failed.
pub(super) fn limit_to_pinned_machine(families: &mut Vec<RequiredFamily>, runs: &[String]) {
    if !runs.is_empty() {
        families.retain(|family| runs.contains(&family.name));
    }
}

/// The names, in lower case, of the machines the hub heard from in the last
/// [`FALLBACK_SECONDS`].
pub(in crate::routes::dispatch) fn heard_machines(
    conn: &Connection,
    now: Timestamp,
) -> Result<HashSet<String>> {
    Ok(fleet::machines(conn)?
        .into_iter()
        .filter(|machine| {
            machine
                .last_seen
                .parse::<Timestamp>()
                .is_ok_and(|seen| now.seconds_since(seen) < FALLBACK_SECONDS)
        })
        .map(|machine| machine.name.to_ascii_lowercase())
        .collect())
}

pub(super) fn allows_continuation(
    conn: &Connection,
    ticket: &ignite_core::dispatch::ReadyTicket,
    machine: &ignite_core::ids::MachineId,
    name: &str,
    app: &str,
) -> Result<bool> {
    if !ticket.pins.admits_machine(name) || !ticket.pins.admits_provider(app) {
        return Ok(false);
    }
    if !ticket.needs.is_empty() {
        let offers = super::super::families::routing::Routing::load(conn)?.offers(name);
        if ticket.unmet_need(offers.as_deref()).is_some() {
            return Ok(false);
        }
    }
    if ticket.needs_os.is_none() && ticket.families.is_empty() {
        return Ok(true);
    }
    Ok(fleet::dispatch_capabilities(conn, machine.as_str())?
        .is_some_and(|(_, os, families)| ticket.platform_fits(os, &families)))
}

/// Drops inherited `provider:` and `machine:` pins on a ready ticket that owns an active release
/// train's `exclusion_conflict` when no active unheld worker can serve them.
///
/// Seen on 2026-12-29: release train 63 deadlocked waiting for an epic child to resolve a
/// conflicting exclusion because the ticket inherited `provider:codex` and `machine:cloud` from
/// its parent epic while `codex` was on a weekly usage hold and local hosts had no codex CLI.
/// Dropping only inherited epic pins unblocks the train without overriding explicit `needs_os`
/// or ticket-level pins.
pub(in crate::routes::dispatch) fn bypass_unservable_inherited_exclusion_pins(
    conn: &Connection,
    ticket: &Ticket,
    pins: &mut Pins,
    heard: &HashSet<String>,
    routing: &Routing,
    asker: Option<&MachineFree>,
    now: Timestamp,
) -> Result<()> {
    let own = ignite_core::pins::from_labels(&ticket.labels);
    let inherited_machine = pins.machine.is_some() && own.machine.is_none();
    let inherited_provider = pins.provider.is_some() && own.provider.is_none();
    if !inherited_machine && !inherited_provider {
        return Ok(());
    }
    let active = ActiveWorkers::load(conn, ticket, heard, routing, asker, now)?;
    if active.serves(ticket, pins) {
        return Ok(());
    }
    if inherited_provider && inherited_machine {
        let mut without_provider = pins.clone();
        without_provider.provider = None;
        if active.serves(ticket, &without_provider) {
            pins.provider = None;
            return Ok(());
        }
        let mut without_machine = pins.clone();
        without_machine.machine = None;
        if active.serves(ticket, &without_machine) {
            pins.machine = None;
            return Ok(());
        }
    }
    if inherited_provider {
        pins.provider = None;
    }
    if inherited_machine {
        pins.machine = None;
    }
    Ok(())
}

struct ActiveWorkers {
    settings: FleetSettings,
    holds: BTreeMap<String, Vec<Hold>>,
    tier: Option<String>,
    machines: Vec<ActiveMachine>,
    cloud: Option<ActiveCloud>,
}

struct ActiveMachine {
    name: String,
    os: Os,
    providers: MachineProviders,
}

enum MachineProviders {
    Offers(Vec<ProviderOffer>),
    Names(Vec<String>),
}

struct ActiveCloud {
    claude_accounts: Vec<String>,
    codex: bool,
}

impl ActiveWorkers {
    fn load(
        conn: &Connection,
        ticket: &Ticket,
        heard: &HashSet<String>,
        routing: &Routing,
        asker: Option<&MachineFree>,
        now: Timestamp,
    ) -> Result<Self> {
        let settings = fleet_settings::settings(conn)?;
        let holds = provider_usage::held(conn, &settings, now)?;
        let reports = capacity::latest(conn, now)?;
        let tier = label(&ticket.labels, "tier:")
            .map(str::to_owned)
            .or_else(|| {
                pins::model_labels(conn, ticket.id.as_str())
                    .ok()
                    .and_then(|labels| labels.tier)
            });
        let mut seen_asker = false;
        let mut machines = Vec::new();
        for machine in fleet::machines(conn)? {
            let is_asker =
                asker.is_some_and(|free| !free.cloud && free.machine.as_str() == machine.id);
            if is_asker {
                seen_asker = true;
            }
            if settings.machine(&machine.name).state != MachineState::Active
                || (!is_asker && !heard.contains(&machine.name.to_ascii_lowercase()))
            {
                continue;
            }
            let providers = if let Some(offers) = asker.filter(|_| is_asker).and_then(asker_offers)
            {
                MachineProviders::Offers(offers)
            } else if let Some(report) = machine
                .id
                .parse::<MachineId>()
                .ok()
                .and_then(|id| reports.get(&id))
            {
                MachineProviders::Offers(dispatch_mix::offers(report))
            } else if let Some(offers) =
                machine_asks::latest(conn, &machine.id)?.and_then(|ask| asker_offers(&ask.free))
            {
                MachineProviders::Offers(offers)
            } else {
                let mut names: Vec<String> =
                    serde_json::from_str(&machine.cli_apps).unwrap_or_default();
                if names.is_empty() {
                    names.extend(
                        fleet::workers(conn, &machine.id)?
                            .into_iter()
                            .map(|worker| worker.app),
                    );
                }
                MachineProviders::Names(names)
            };
            let (os, _) = fleet::parse_dispatch_capabilities(&machine.os, &machine.families)?;
            machines.push(ActiveMachine {
                name: machine.name,
                os,
                providers,
            });
        }
        if !seen_asker && let Some(free) = asker.filter(|free| !free.cloud) {
            let name = free.name.as_deref().unwrap_or(free.machine.as_str());
            if settings.machine(name).state == MachineState::Active
                && let Some(offers) = asker_offers(free)
            {
                machines.push(ActiveMachine {
                    name: name.to_owned(),
                    os: free.os,
                    providers: MachineProviders::Offers(offers),
                });
            }
        }
        let cloud = routing
            .cloud
            .as_ref()
            .filter(|pool| {
                pool.listener.is_some() && heard.contains(&pool.launcher.to_ascii_lowercase())
            })
            .map(|pool| {
                let policy = settings.cloud();
                let claude_accounts = if policy.enabled {
                    pool.session_limits(&settings)
                        .into_iter()
                        .filter_map(|(provider, limit)| (limit > 0).then_some(provider))
                        .collect()
                } else {
                    Vec::new()
                };
                let codex = policy.codex_sessions > 0 && pool.codex_driver().is_ok();
                ActiveCloud {
                    claude_accounts,
                    codex,
                }
            });
        Ok(Self {
            settings,
            holds,
            tier,
            machines,
            cloud,
        })
    }

    fn serves(&self, ticket: &Ticket, pins: &Pins) -> bool {
        let local = self.machines.iter().any(|machine| {
            pins.admits_machine(&machine.name)
                && ticket.needs_os.is_none_or(|needed| needed == machine.os)
                && self.machine_serves_provider(&machine.providers, pins)
        });
        if local {
            return true;
        }
        let Some(cloud) = &self.cloud else {
            return false;
        };
        if !pins.admits_machine(CLOUD_MACHINE)
            || ticket.needs_os.is_some_and(|needed| needed != Os::Linux)
        {
            return false;
        }
        let claude = cloud
            .claude_accounts
            .iter()
            .any(|provider| self.provider_name_serves(provider, pins));
        if claude {
            return true;
        }
        let codex = CloudProvider::Codex.as_str();
        cloud.codex
            && pins.admits_provider(codex)
            && self
                .settings
                .provider(codex)
                .takes_ticket(pins.pinned_to_provider(codex))
            && self.holds.get(codex).is_none_or(Vec::is_empty)
    }

    fn machine_serves_provider(&self, providers: &MachineProviders, pins: &Pins) -> bool {
        match providers {
            MachineProviders::Offers(offers) => {
                let loads = dispatch_mix::peer_loads(offers, &self.settings, &self.holds);
                ignite_core::mix::choose(&loads, offers, self.tier.as_deref(), pins).is_ok()
            }
            MachineProviders::Names(names) => names
                .iter()
                .any(|name| self.provider_name_serves(name, pins)),
        }
    }

    fn provider_name_serves(&self, name: &str, pins: &Pins) -> bool {
        pins.admits_provider(name)
            && self
                .settings
                .provider(name)
                .takes_ticket(pins.pinned_to_provider(name))
            && self.holds.get(name).is_none_or(|windows| {
                let model_ids = BTreeMap::new();
                let model = model_for_tier(name, self.tier.as_deref(), &model_ids, None);
                windows.iter().all(|hold| !hold.holds_model(model))
            })
    }
}

fn asker_offers(free: &MachineFree) -> Option<Vec<ProviderOffer>> {
    if let Some(room) = &free.room {
        return Some(room.providers.clone());
    }
    if !free.idle_workers.is_empty() {
        return Some(
            free.idle_workers
                .iter()
                .map(|worker| ProviderOffer {
                    name: worker.app.clone(),
                    tiers: worker.models.clone(),
                    model_ids: worker.model_ids.clone(),
                    default_model: worker.default_model.clone(),
                })
                .collect(),
        );
    }
    None
}
