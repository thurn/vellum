//! Admission for new automatic handoffs. A reservation, running worker,
//! manual launch or explicit machine pin is already a placement decision.
//! Repairs and finished saved work retain their place ahead of new builds.
//! Nightly audit jobs are pinned, have no code landing, and are accounted
//! against their own nightly allowance.

use super::{CLOUD_MACHINE, CLOUD_MACHINE_PREFIX, families, queue};
use ignite_core::admission::{LandingCost, Service};
use ignite_core::config::Os;
use ignite_core::dispatch::{ReadyTicket, RequiredFamily, SavedWork};
use ignite_core::dispatch_pressure::{RESOURCE_DRAIN_WAIT, drain_paused};

use ignite_core::protocol::cloud::CloudProvider;
use ignite_core::protocol::tickets::LandedWork;
use ignite_core::time::Timestamp;
use ignite_store::hub::{meta, tickets};
use ignite_store::{Result, StoreError};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

const KEY: &str = "adaptive_dispatch_v1";
const HISTORY_SECONDS: f64 = 7. * 86400.;
const REFRESH_SECONDS: f64 = 60.;

type Resource = String;

#[derive(Default, Serialize, Deserialize)]
struct Drain {
    pending_cpu_s: f64,
    minutes: Option<f64>,
    paused: bool,
}

#[derive(Default, Serialize, Deserialize)]
struct Costs {
    fleet: LandingCost,
    cloud: LandingCost,
}

#[derive(Default, Serialize, Deserialize)]
pub(super) struct Snapshot {
    enabled: bool,
    measured: Option<Timestamp>,
    classes: BTreeMap<String, Costs>,
    resources: BTreeMap<Resource, Drain>,
}

pub fn publish(conn: &Connection, enabled: bool) -> Result<()> {
    if enabled != read(conn)?.enabled {
        write(
            conn,
            &Snapshot {
                enabled,
                ..Snapshot::default()
            },
        )?;
    }
    Ok(())
}

fn read(conn: &Connection) -> Result<Snapshot> {
    let Some(json) = meta::mark(conn, KEY)? else {
        return Ok(Snapshot::default());
    };
    serde_json::from_str(&json).map_err(|e| StoreError::Invalid(e.to_string()))
}

fn write(conn: &Connection, snapshot: &Snapshot) -> Result<()> {
    let value = serde_json::to_string(snapshot).map_err(|e| StoreError::Invalid(e.to_string()))?;
    meta::set_mark(conn, KEY, &value)
}

/// Turns the controls on with `resource` paused as of `now`, for tests of other routes.
#[cfg(test)]
pub(crate) fn pause_for_test(conn: &Connection, resource: &str, now: Timestamp) -> Result<()> {
    let mut snapshot = Snapshot {
        enabled: true,
        measured: Some(now),
        ..Snapshot::default()
    };
    snapshot.resources.insert(
        resource.to_owned(),
        Drain {
            paused: true,
            minutes: Some(31.),
            ..Drain::default()
        },
    );
    write(conn, &snapshot)
}

pub fn enabled(conn: &Connection) -> Result<bool> {
    Ok(read(conn)?.enabled)
}

pub(super) fn load(conn: &Connection, now: Timestamp) -> Result<Snapshot> {
    let mut policy = read(conn)?;
    if policy
        .measured
        .is_some_and(|at| now.seconds_since(at) > 5. * REFRESH_SECONDS)
    {
        policy.resources.clear();
        policy.classes.clear();
    }
    Ok(policy)
}

// Use the same path test before a start and after a landing. A mixed
// change cannot use the card-only cost expectation.
fn class(files: &[String]) -> &'static str {
    if !files.is_empty() && files.iter().all(|f| f.starts_with("engine/cards/")) {
        return "cards";
    }
    ["engine", "client", "ignite", "tools"]
        .into_iter()
        .find(|area| files.iter().any(|f| f.split('/').next() == Some(area)))
        .unwrap_or("other")
}

fn resources(families: &[RequiredFamily], os: Option<Os>, needs: Option<Os>) -> BTreeSet<Resource> {
    let mut resources = BTreeSet::new();
    if let Some(required) = needs {
        resources.insert(required.as_str().to_owned());
    }
    for f in families {
        if f.platforms.is_any() {
            resources.insert("portable".to_owned());
        } else if let Some(host) = os.filter(|host| f.platforms.supports(*host)) {
            resources.insert(host.as_str().to_owned());
        }
    }
    if resources.is_empty() {
        resources.insert("portable".to_owned());
    }
    resources
}

fn cloud(machine: &str) -> bool {
    machine == CLOUD_MACHINE || machine.starts_with(CLOUD_MACHINE_PREFIX)
}

impl Snapshot {
    /// Give an idle cloud launcher one poll to take a card. Once a
    /// deferral was recorded, the next local ask can take it regardless
    /// of stale cloud heartbeats or provider balance.
    pub(super) fn prefers_cloud(
        &self,
        conn: &Connection,
        t: &ReadyTicket,
        now: Timestamp,
    ) -> Result<bool> {
        if !self.enabled
            || t.pins.machine.is_some()
            || t.pins.provider.is_some()
            || !t.pins.cooling.is_empty()
            || !t.pins.admits_provider(CloudProvider::Codex.as_str())
            || t.saved_work != SavedWork::None
            || class(&t.files) != "cards"
            || self.blocked(t, Some(Os::Linux), true).is_some()
        {
            return Ok(false);
        }
        let Some(ask) = ignite_store::hub::machine_asks::latest(conn, CLOUD_MACHINE)? else {
            return Ok(false);
        };
        if !ask.free.cloud
            || ask.nothing.is_none()
            || ask.free.free_ticket_trees == 0
            || ask.free.master_only
            || now.seconds_since(ask.at) > 60.
            || !ignite_core::dispatch::platform_fits(&ask.free, t)
            || !ignite_core::dispatch::cores_fit(&ask.free, t)
        {
            return Ok(false);
        }
        let policy = ignite_store::hub::fleet_settings::settings(conn)?.cloud();
        Ok(policy.enabled
            && policy.max_sessions > 0
            && ignite_store::hub::placement_deferrals::first(conn, &t.id)?.is_none())
    }

    pub(super) fn priority(&self, t: &ReadyTicket) -> u8 {
        if !self.enabled
            || queue::held::holds_master(t)
            || t.saved_work == SavedWork::Finished
            || t.ahead_since.is_some()
        {
            0
        } else if t.labels.iter().any(|l| l == "audit") || class(&t.files) == "cards" {
            1
        } else {
            2
        }
    }

    pub(super) fn blocked(
        &self,
        t: &ReadyTicket,
        os: Option<Os>,
        on_cloud: bool,
    ) -> Option<String> {
        // A fleet check of a staging failure that a cloud landing found keeps that landing
        // waiting, so it runs like a ticket holding master back.
        if !self.enabled
            || queue::held::holds_master(t)
            || t.baseline_verification
            || t.pins.machine.is_some()
            || t.saved_work == SavedWork::Finished
        {
            return None;
        }
        if on_cloud {
            let kind = class(&t.files);
            return self.classes.get(kind).filter(|cost|cost.cloud.too_expensive(&cost.fleet))
                .map(|_|format!("{} waits for the local fleet because cloud CPU per {kind} landing exceeds twice the fleet cost",t.id));
        }
        if !t.needs_build_slot {
            return None;
        }
        resources(&t.families,os,t.needs_os).into_iter().find_map(|name|{
            let load=self.resources.get(&name)?;
            load.paused.then(||format!("{} waits for {name} {RESOURCE_DRAIN_WAIT} 15 minutes ({:.1} minutes pending)",t.id,load.minutes.unwrap_or_default()))
        })
    }
}

pub(super) fn blocks_chain(
    conn: &Connection,
    t: &ReadyTicket,
    machine: &str,
    now: Timestamp,
) -> Result<bool> {
    let policy = load(conn, now)?;
    if !policy.enabled {
        return Ok(false);
    }
    let os = conn
        .query_row("SELECT os FROM machines WHERE id=?1", [machine], |r| {
            r.get::<_, String>(0)
        })
        .optional()?;
    Ok(policy
        .blocked(t, os.as_deref().and_then(parse_os), cloud(machine))
        .is_some())
}

fn parse_os(os: &str) -> Option<Os> {
    [Os::Macos, Os::Linux, Os::Windows]
        .into_iter()
        .find(|value| value.as_str() == os)
}

// Read command history outside the writer transaction. Each pass sees one
// consistent snapshot and publishes only the small aggregate. A concurrent
// policy change wins over a sample started before the change.
pub(crate) fn refresh(conn: &mut Connection, now: Timestamp) -> Result<()> {
    // This snapshot only reads, so it never upgrades to a write lock; the write below takes
    // its own `IMMEDIATE` transaction.
    let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Deferred)?;
    let previous = read(&tx)?;
    if !previous.enabled
        || previous
            .measured
            .is_some_and(|at| now.seconds_since(at) < REFRESH_SECONDS)
    {
        return Ok(());
    }
    let mut snapshot = Snapshot {
        enabled: true,
        measured: Some(now),
        ..Snapshot::default()
    };
    let mut history = History::default();
    history.landed(&tx, now, &mut snapshot.classes)?;
    history.service(&tx, now)?;
    history.pending(&tx, now, &snapshot.classes, &mut snapshot.resources)?;
    for (name, drain) in &mut snapshot.resources {
        drain.minutes = history
            .service
            .get(name)
            .and_then(|s| s.minutes_to_drain(drain.pending_cpu_s));
        drain.paused = drain_paused(
            previous.resources.get(name).is_some_and(|d| d.paused),
            drain.minutes,
        );
    }
    tx.commit()?;
    let writer = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    let current = read(&writer)?;
    if current.enabled && current.measured == previous.measured {
        write(&writer, &snapshot)?;
    }
    writer.commit()?;
    Ok(())
}

#[derive(Default)]
struct History {
    service: BTreeMap<Resource, Service>,
    spent: BTreeMap<String, f64>,
    paths: BTreeSet<String>,
    fleet: LandingCost,
}

impl History {
    fn landed(
        &mut self,
        conn: &Connection,
        now: Timestamp,
        classes: &mut BTreeMap<String, Costs>,
    ) -> Result<()> {
        // Bound both windows by recent record IDs. Exclude a landing
        // straddling the horizon, which would understate its CPU.
        let mut stmt=conn.prepare(
            "WITH work AS (
             SELECT ticket, sum(cpu_s) cpu,
                    sum(CASE WHEN machine=?3 OR machine GLOB ?4 THEN cpu_s ELSE 0 END) cloud_cpu
             FROM records
             WHERE id>(SELECT max(id)-65536 FROM records)
                AND at>=?1 AND at<=?2 AND ticket IS NOT NULL AND cpu_s>0
             GROUP BY ticket)
             SELECT work.ticket,work.cpu,t.machine,
             CASE WHEN t.status='in_progress' THEN NULL ELSE t.landed END,t.claimed_at,
             (SELECT min(id) FROM records WHERE ticket=work.ticket)>(SELECT max(id)-65536 FROM records),work.cloud_cpu
             FROM work JOIN tickets t ON t.id=work.ticket
             WHERE t.landed_at>=?1 OR t.status='in_progress'")?;
        let since = now.plus_seconds(-HISTORY_SECONDS).to_string();
        let mut rows = stmt.query(params![
            since,
            now.to_string(),
            CLOUD_MACHINE,
            format!("{CLOUD_MACHINE_PREFIX}*")
        ])?;
        while let Some(row) = rows.next()? {
            let cpu_s: f64 = row.get(1)?;
            let Some(raw) = row.get::<_, Option<String>>(3)? else {
                self.spent.insert(row.get(0)?, cpu_s);
                continue;
            };
            let Some(machine) = row.get::<_, Option<String>>(2)? else {
                continue;
            };
            if row
                .get::<_, Option<String>>(4)?
                .is_none_or(|claimed| claimed < since)
                || !row.get::<_, bool>(5)?
            {
                continue;
            }
            let Ok(landed) = serde_json::from_str::<LandedWork>(&raw) else {
                continue;
            };
            if landed.files.is_empty() {
                continue;
            }
            let costs = classes.entry(class(&landed.files).to_owned()).or_default();
            // A reclaimed ticket can have both kinds of worker. Count CPU
            // where the work ran and the one landing where it finished.
            let cloud_cpu: f64 = row.get(6)?;
            let fleet_cpu = (cpu_s - cloud_cpu).max(0.);
            costs.cloud.cpu_s += cloud_cpu;
            costs.fleet.cpu_s += fleet_cpu;
            self.fleet.cpu_s += fleet_cpu;
            if cloud(&machine) {
                costs.cloud.landings += 1;
            } else {
                self.fleet.landings += 1;
                costs.fleet.landings += 1;
            }
            self.paths.extend(landed.files);
        }
        Ok(())
    }

    fn service(&mut self, conn: &Connection, now: Timestamp) -> Result<()> {
        let platforms = families::platforms(conn)?;
        let mut stmt = conn.prepare(
            "SELECT r.family,r.at,r.cpu_s,m.os,r.machine FROM records r
             LEFT JOIN machines m ON m.id=r.machine WHERE r.at>=?1 AND r.at<=?2
             AND r.cpu_s>0 ORDER BY r.at DESC LIMIT 65536",
        )?;
        let mut rows = stmt.query(params![
            now.plus_seconds(-21600.).to_string(),
            now.to_string()
        ])?;
        while let Some(row) = rows.next()? {
            if cloud(row.get_ref(4)?.as_str().unwrap_or_default()) {
                continue;
            }
            let family = row.get::<_, Option<String>>(0)?;
            let os = row.get::<_, Option<String>>(3)?;
            let resource = match family.as_ref().and_then(|f| platforms.get(f)) {
                Some(p) if !p.is_any() => os.as_deref().unwrap_or("unknown"),
                _ => "portable",
            };
            let Ok(at) = row.get::<_, String>(1)?.parse() else {
                continue;
            };
            self.service
                .entry(resource.to_owned())
                .or_default()
                .observe(now.seconds_since(at), row.get(2)?);
        }
        Ok(())
    }

    fn pending(
        &self,
        conn: &Connection,
        now: Timestamp,
        classes: &BTreeMap<String, Costs>,
        resources_due: &mut BTreeMap<Resource, Drain>,
    ) -> Result<()> {
        let requirements = families::Requirements::load(conn)?;
        let paths: Vec<_> = self.paths.iter().cloned().collect();
        let mut stmt = conn.prepare(
            "WITH held AS (
             SELECT id,machine FROM tickets WHERE status='in_progress'
             UNION SELECT ticket,machine FROM reservations WHERE expires_at>?1)
             SELECT held.id,held.machine,m.os FROM held LEFT JOIN machines m ON m.id=held.machine",
        )?;
        let mut rows = stmt.query([now.to_string()])?;
        let mut seen = BTreeSet::new();
        while let Some(row) = rows.next()? {
            let id: String = row.get(0)?;
            if !seen.insert(id.clone())
                || row.get::<_, Option<String>>(1)?.is_none_or(|m| cloud(&m))
            {
                continue;
            }
            let Some(t) = tickets::load(conn, &id)? else {
                continue;
            };
            let os = row
                .get::<_, Option<String>>(2)?
                .as_deref()
                .and_then(parse_os)
                .or(t.needs_os);
            let text = format!("{}\n{}", t.body, t.acceptance);
            let files =
                queue::resolved_files(&queue::named_implementation_files(&text, &paths), &paths);
            if !requirements.needs_build_slot(&t, os, t.cores.unwrap_or_default(), &files) {
                continue;
            }
            let expected = classes
                .get(class(&files))
                .and_then(|costs| costs.fleet.per_landing())
                .or_else(|| self.fleet.per_landing());
            let Some(cpu) = expected else {
                continue;
            };
            let remaining = (cpu - self.spent.get(&id).copied().unwrap_or_default()).max(0.);
            let required = requirements.for_ticket(&t, os, &files);
            let pools = resources(&required.families, os, t.needs_os);
            // One ticket's estimate is shared among its resource pools.
            let share = remaining / f64::from(u32::try_from(pools.len()).expect("four resources"));
            for name in pools {
                resources_due.entry(name).or_default().pending_cpu_s += share;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "dispatch_adaptive_tests.rs"]
mod tests;
