//! The cloud as a dispatch machine: the launcher's daemon asks `POST /next` with `cloud: true`,
//! and the hub answers as for one Linux pseudo-machine named `cloud` whose capabilities and
//! cores come from `[pool.cloud]`, and which runs every regression family whose platforms
//! include Linux except those `[pool.cloud] skips` names. Whether it starts anything is the fleet's
//! cloud policy ([`ignite_core::fleet::CloudPolicy`]): `enabled` and `max_sessions` govern Claude
//! sessions only, while `codex_sessions` caps how many Codex Cloud sessions dispatch keeps open.
//! Automatic Codex dispatch also obeys the `codex` provider's settings, as a local codex worker
//! does: the provider must be switched on with a positive share (at share 0 only tickets pinned
//! `provider:codex` go), and no usage hold may be in force on any of its windows. Codex Cloud
//! tasks draw on the same plan as local codex workers, so share 0 and a hold both mean "don't
//! spend this provider".
//!
//! A manual launch (`ignite fleet cloud launch <ticket>`, in `dispatch_cloud_manual.rs`) comes
//! first: while the cloud holds a manual reservation the launcher has not launched, each ask is
//! given it when its account has room. It counts as an open session of its provider, but neither
//! the off switch nor `codex_sessions` refuses it. The launcher is given only manual reservations
//! of the providers its ask offers (each `room.providers` name that is a [`CloudProvider`]; an
//! ask without room is Claude's). Next, if the ask offers Codex and fewer Codex sessions are open
//! than `codex_sessions`, and the `codex` provider takes new work, dispatch picks the next
//! cloud-eligible ready ticket the provider's settings allow for Codex. A manual launch bypasses
//! the provider's settings and holds. Ordinary
//! queue dispatch for the cloud remains Claude's alone: it sees only the Claude offer.
//!
//! The operator's fleet-wide hand-off pause and a full emergency hold automatic cloud dispatch
//! of both providers, as they hold every fleet machine (see [`fleet_hold`]). A fleet machine's
//! daemon stops asking `/next` while either is in force, but the launcher asks on the cloud's
//! behalf and never looked, so on 2026-12-08 Codex Cloud sessions were started for two hours
//! while every machine was paused for a project rename, and their landings forced the rename
//! to be rebased and gated again three times. A pause that still hands off the tickets holding
//! `master` back lets the cloud take only those, and only through Claude queue dispatch, since
//! automatic Codex dispatch does not look at what holds `master`. A manual launch is a person's
//! own request for one ticket, so neither holds it.
//!
//! A cloud session is open from its reservation, which is recorded for the machine `cloud`,
//! until its ticket is no longer in progress on a cloud machine (`cloud-<session>`), which is
//! when its work token is revoked.

use std::collections::{HashMap, HashSet};

use std::collections::BTreeMap;

use rusqlite::{Connection, params};

use ignite_core::config::{CloudPool, Os};
use ignite_core::dispatch::{ReadyTicket, SavedWork};
use ignite_core::dispatch_pressure::DispatchPressure;
use ignite_core::fleet::FleetSettings;
use ignite_core::ids::{CloudSessionId, MachineId, SessionId, TicketId};
use ignite_core::protocol::cloud::{
    CloudProvider, CloudStatus, MISROUTE_DAYS, Misroutes, OpenCloudSession,
};
use ignite_core::protocol::hub::{MachineFree, Reservation};
use ignite_core::protocol::tickets::Status;
use ignite_core::time::Timestamp;
use ignite_store::hub::{cloud_launches, emergency, fleet, fleet_settings, machine_asks, tickets};
use ignite_store::{Result, StoreError};

use super::super::cloud_work::account_of_reservation;
use super::super::families::routing::{CLOUD_MACHINE, Routing};

/// The prefix of the machine a cloud session claims and works as, `cloud-<session>`.
pub const CLOUD_MACHINE_PREFIX: &str = "cloud-";

/// What a cloud ask becomes: the pseudo-machine to dispatch for, or why nothing starts.
pub(in crate::routes::dispatch) enum Ask {
    Machine(Box<MachineFree>),
    /// A manual launch's reservation, which the launcher has not launched yet.
    Manual(Box<Reservation>),
    /// Automatic Codex Cloud dispatch picked `ticket`; the write half re-checks and reserves it
    /// for `cloud` with provider `codex`.
    Codex {
        ticket: TicketId,
        machine: Box<MachineFree>,
    },
    /// No session starts, and why; `machine` is the pseudo-machine's ask, which `/next` records
    /// like any answer so that the Fleet page shows the latest reason.
    Refused {
        reason: String,
        machine: Box<MachineFree>,
    },
}

/// Turns the launcher's ask on the cloud's behalf into the cloud pseudo-machine's, or says why
/// no session starts. `asker` is the asking machine's registered name. `Err` holds a refusal
/// of the request itself: no `[pool.cloud]`, or an asker that is not its launcher. It only
/// reads, like the rest of the choice `/next` makes before it takes the write lock.
pub(in crate::routes::dispatch) fn ask(
    conn: &Connection,
    free: &MachineFree,
    asker: &str,
    now: Timestamp,
) -> Result<std::result::Result<Ask, String>> {
    let routing = Routing::load(conn)?;
    let Some(cloud) = &routing.cloud else {
        return Ok(Err("no [pool.cloud] is configured".to_owned()));
    };
    if !asker.eq_ignore_ascii_case(&cloud.launcher) {
        return Ok(Err(format!(
            "only {} asks on the cloud's behalf",
            cloud.launcher
        )));
    }
    let settings = fleet_settings::settings(conn)?;
    let policy = settings.cloud();
    let sessions = open_sessions(conn, now)?;
    let open_claude = count_account(&sessions, CloudProvider::Claude.as_str());
    let open_codex = count_provider(&sessions, CloudProvider::Codex);
    let mut providers = launcher_providers(free);
    // A waiting Claude reservation must not block a manual Codex launch behind it.
    if open_claude >= policy.max_sessions {
        providers.retain(|provider| *provider != CloudProvider::Claude);
    }
    if !providers.is_empty()
        && let Some(reservation) = cloud_launches::waiting(conn, CLOUD_MACHINE, &providers)?
    {
        return Ok(Ok(Ask::Manual(Box::new(reservation))));
    }
    let hold = fleet_hold(conn, now)?;
    let limits = cloud.session_limits(&settings);
    let places = Places::of(free, &limits, &sessions);
    // Each session has a container of its own, so a ticket always has the whole container's
    // cores and its own build: with no `admit_cores` the cores are not shared among the
    // cloud's tickets, and each free session is a free build slot.
    let free_sessions = places.limit.saturating_sub(places.open);
    let platforms = super::super::families::platforms(conn)?;
    let families = cloud.families(platforms.iter().map(|(name, p)| (name.as_str(), p)));
    let machine = MachineFree {
        machine: MachineId::new(CLOUD_MACHINE).map_err(|e| StoreError::Invalid(e.to_string()))?,
        os: Os::Linux,
        idle_workers: free.idle_workers.clone(),
        free_ticket_trees: free_sessions,
        free_cores: f64::from(cloud.cores),
        admit_cores: None,
        pressure: Some(DispatchPressure {
            build_slots: places.limit,
            build_slots_free: free_sessions,
            ..DispatchPressure::default()
        }),
        families: families.clone(),
        name: Some(CLOUD_MACHINE.to_owned()),
        justiciar_only: false,
        master_only: free.master_only || hold == Hold::ExceptHoldingMaster,
        explain: free.explain,
        room: claude_room(free, &limits, &sessions),
        offers: routing.offers(CLOUD_MACHINE),
        cloud: true,
        refuse_paths: cloud.refuse_paths.clone(),
    };
    if let Hold::Everything(reason) = hold {
        return Ok(Ok(Ask::Refused {
            reason,
            machine: Box::new(machine),
        }));
    }
    let mut codex_refusal = None;
    if providers.contains(&CloudProvider::Codex)
        && hold == Hold::None
        && open_codex < policy.codex_sessions
        && cloud.listener.is_some()
        && cloud.codex_driver().is_ok()
    {
        match codex_choice(conn, &settings, &routing, cloud, &families, now)? {
            CodexChoice::Ticket(ticket) => {
                return Ok(Ok(Ask::Codex {
                    ticket,
                    machine: Box::new(machine),
                }));
            }
            CodexChoice::Refused(reason) => codex_refusal = Some(reason),
            CodexChoice::Nothing => {}
        }
    }
    let refusal = if !policy.enabled {
        Some(codex_refusal.unwrap_or_else(|| "the cloud is off".to_owned()))
    } else if cloud.listener.is_none() {
        Some("[pool.cloud] names no listener, so no cloud session could reach the hub".to_owned())
    } else {
        places
            .refusal()
            .map(|reason| codex_refusal.unwrap_or(reason))
    };
    Ok(Ok(match refusal {
        Some(reason) => Ask::Refused {
            reason,
            machine: Box::new(machine),
        },
        None => Ask::Machine(Box::new(machine)),
    }))
}

#[path = "dispatch_cloud_limits.rs"]
mod limits;
pub use limits::count_account;
#[path = "dispatch_cloud_idle.rs"]
mod idle;
pub use idle::{IdleCloud, idle_cloud};
use limits::{Places, claude_room};

/// What automatic Codex dispatch decides when its counts and the cloud's own settings allow it.
enum CodexChoice {
    Ticket(TicketId),
    /// The codex provider's own settings or a usage hold refuse, and why.
    Refused(String),
    /// Nothing is ready for Codex, for a reason that is not the provider's settings.
    Nothing,
}

/// Picks a ticket for Codex, or says that the codex provider's usage hold, switch or share
/// is why none is taken.
fn codex_choice(
    conn: &Connection,
    settings: &FleetSettings,
    routing: &Routing,
    cloud: &CloudPool,
    families: &[String],
    now: Timestamp,
) -> Result<CodexChoice> {
    if let Some(reason) = codex_hold(conn, now)? {
        return Ok(CodexChoice::Refused(reason));
    }
    if let Some(ticket) = pick_codex(conn, settings, routing, cloud, families, now)? {
        return Ok(CodexChoice::Ticket(ticket));
    }
    let setting = settings.provider(CloudProvider::Codex.as_str());
    Ok(if setting.takes_ticket(false) {
        CodexChoice::Nothing
    } else {
        CodexChoice::Refused(format!("codex is {}", setting.state()))
    })
}

/// What the operator's fleet-wide pause or an emergency holds of automatic cloud dispatch.
#[derive(Debug, PartialEq, Eq)]
enum Hold {
    None,
    /// Only Claude queue dispatch of the tickets that hold `master` back may go on.
    ExceptHoldingMaster,
    /// Nothing starts, and why.
    Everything(String),
}

/// The hold in force at `now`: a full emergency or `ignite pool pause --all` holds everything,
/// `ignite pool pause --all --except-holding-master` all but the tickets holding `master`.
fn fleet_hold(conn: &Connection, now: Timestamp) -> Result<Hold> {
    if let Some(emergency) = emergency::dispatch_hold(conn, now)? {
        return Ok(Hold::Everything(format!(
            "emergency {} pauses hand-offs",
            emergency.ticket
        )));
    }
    Ok(match fleet::fleet_pause(conn, now)? {
        fleet::FleetPause::None => Hold::None,
        fleet::FleetPause::ExceptHoldingMaster => Hold::ExceptHoldingMaster,
        fleet::FleetPause::Everything => {
            Hold::Everything("hand-offs are paused across the fleet".to_owned())
        }
    })
}

/// Reserves `ticket` for `cloud` with provider `codex` inside `/next`'s write transaction,
/// re-checking that it is still open, unclaimed and unreserved, that open Codex sessions are
/// still below `codex_sessions`, and that the `codex` provider still takes this ticket and has no
/// usage hold. Returns `Ok(None)` if another ask took the ticket or filled the slot in between,
/// or if the operator's settings or a usage sample changed since `ask`.
pub(in crate::routes::dispatch) fn reserve_codex(
    conn: &Connection,
    ticket: &TicketId,
    now: Timestamp,
) -> Result<Option<Reservation>> {
    let settings = fleet_settings::settings(conn)?;
    let policy = settings.cloud();
    let open_codex = count_provider(&open_sessions(conn, now)?, CloudProvider::Codex);
    if open_codex >= policy.codex_sessions
        || fleet_hold(conn, now)? != Hold::None
        || codex_hold(conn, now)?.is_some()
    {
        return Ok(None);
    }
    let Some(row) = tickets::load(conn, ticket.as_str())? else {
        return Ok(None);
    };
    let provider = CloudProvider::Codex.as_str();
    let mut pins = ignite_store::hub::pins::of(conn, ticket.as_str())?;
    pins.reserved = super::super::queue::pins::reserved_against(
        conn,
        ticket.as_str(),
        &settings.reservations.clone().unwrap_or_default(),
    )?;
    let reserved = pins.reserved.iter().map(|(provider, _)| provider.clone());
    pins.excluded.extend(reserved);
    if ignite_store::hub::train::nomination::holding_owner(conn)?.as_ref() == Some(&row.id) {
        let heard = super::super::queue::pins::heard_machines(conn, now)?;
        let routing = Routing::load(conn)?;
        super::super::queue::pins::bypass_unservable_inherited_exclusion_pins(
            conn, &row, &mut pins, &heard, &routing, None, now,
        )?;
    }
    if !pins.admits_provider(provider)
        || !settings
            .provider(provider)
            .takes_ticket(pins.pinned_to_provider(provider))
    {
        return Ok(None);
    }
    if row.status != Status::Open
        || row.assignee.is_some()
        || fleet::reservation_of(conn, ticket.as_str())?.is_some()
    {
        return Ok(None);
    }
    let invalid = |error: ignite_core::ids::IdError| StoreError::Invalid(error.to_string());
    let reservation = Reservation {
        ticket: ticket.clone(),
        machine: MachineId::new(CLOUD_MACHINE).map_err(invalid)?,
        session: SessionId::new(format!("reservation-{}", fleet::reservation_code()?))
            .map_err(invalid)?,
        expires_at: now.plus_seconds(fleet::RESERVATION_SECONDS),
        code: fleet::reservation_code()?,
        provider: Some(CloudProvider::Codex.as_str().to_owned()),
        master_blocker: false,
    };
    fleet::reserve(conn, &reservation)?;
    Ok(Some(reservation))
}

/// Why the codex provider is on a usage hold, if any window holds it. Any hold counts, whatever
/// its model family, because the hub does not know which model a Codex Cloud task runs.
/// `provider_usage::held` already leaves out holds that `ignore_usage_threshold` waives.
fn codex_hold(conn: &Connection, now: Timestamp) -> Result<Option<String>> {
    let holds = super::super::usage::holds(conn, now)?;
    Ok(holds
        .get(CloudProvider::Codex.as_str())
        .and_then(|windows| windows.first())
        .map(|hold| format!("codex is on a usage hold ({})", hold.describe())))
}

fn count_provider(sessions: &[OpenCloudSession], provider: CloudProvider) -> u32 {
    u32::try_from(
        sessions
            .iter()
            .filter(|session| session.provider == provider)
            .count(),
    )
    .unwrap_or(u32::MAX)
}

/// Cooldowns after repeated pre-claim Codex Cloud releases on the same ticket within 24 hours:
/// 5 min after the first, 15 min after the second, 30 min after the third, and 60 min after
/// the fourth or more.
const CODEX_PRECLAIM_BACKOFF_SECONDS: [f64; 4] =
    [5.0 * 60.0, 15.0 * 60.0, 30.0 * 60.0, 60.0 * 60.0];

/// Recent pre-claim Codex Cloud releases for one ticket within the last 24 hours.
struct CodexPreclaimReleases {
    count: usize,
    latest: Timestamp,
}

impl CodexPreclaimReleases {
    fn in_cooldown(&self, now: Timestamp) -> bool {
        let index = self
            .count
            .saturating_sub(1)
            .min(CODEX_PRECLAIM_BACKOFF_SECONDS.len() - 1);
        self.latest
            .plus_seconds(CODEX_PRECLAIM_BACKOFF_SECONDS[index])
            > now
    }
}

/// The first ticket of [`codex_eligible`], which automatic Codex dispatch starts next.
fn pick_codex(
    conn: &Connection,
    settings: &FleetSettings,
    routing: &Routing,
    cloud: &CloudPool,
    families: &[String],
    now: Timestamp,
) -> Result<Option<TicketId>> {
    let eligible = codex_eligible(conn, settings, routing, cloud, families, now)?;
    Ok(eligible.into_iter().next())
}

/// Codex gives tickets that hold back `master` first choice, then prefers tickets pinned to it.
/// A failed launch or a release of unfinished work puts a ticket behind other ordinary work
/// for 24 hours. A worker that released a saved landing during a freeze used to lose its place
/// for the whole day, even after the freeze lifted. Keep saved landings in queue order after a
/// claim. The hold for repeated counted releases still applies.
fn codex_eligible(
    conn: &Connection,
    settings: &FleetSettings,
    routing: &Routing,
    cloud: &CloudPool,
    families: &[String],
    now: Timestamp,
) -> Result<Vec<TicketId>> {
    let ready = super::super::queue::ready_for_cloud(conn, CLOUD_MACHINE, now)?;
    let adaptive = super::super::adaptive::load(conn, now)?;
    let preclaim = codex_preclaim_releases(conn, now)?;
    let recent_releases = codex_released_recently(conn, now)?;
    let setting = settings.provider(CloudProvider::Codex.as_str());
    let mut eligible: Vec<_> = ready
        .into_iter()
        .filter(|ticket| {
            adaptive.blocked(ticket, Some(Os::Linux), true).is_none()
                && setting.takes_ticket(
                    ticket
                        .pins
                        .pinned_to_provider(CloudProvider::Codex.as_str()),
                )
                && !preclaim
                    .get(ticket.id.as_str())
                    .is_some_and(|releases| releases.in_cooldown(now))
                && super::super::cloud_manual::ready_refusal(
                    ticket,
                    routing,
                    cloud,
                    families,
                    CloudProvider::Codex.as_str(),
                )
                .is_none()
        })
        .collect();
    eligible.sort_by_key(|ticket| {
        let released_recently = preclaim.contains_key(ticket.id.as_str())
            || (ticket.saved_work != SavedWork::Finished
                && recent_releases.contains(ticket.id.as_str()));
        let pinned_codex = ticket
            .pins
            .provider
            .as_deref()
            .is_some_and(|pin| pin.eq_ignore_ascii_case(CloudProvider::Codex.as_str()));
        (
            !super::super::queue::held::holds_master(ticket),
            released_recently,
            !pinned_codex,
            adaptive.priority(ticket),
        )
    });
    Ok(eligible.into_iter().map(|ticket| ticket.id).collect())
}

/// Pre-claim Codex Cloud releases per ticket in the last 24 hours: minted exchange codes bound to
/// a Codex thread that were revoked without ever being traded by `ignite start`.
fn codex_preclaim_releases(
    conn: &Connection,
    now: Timestamp,
) -> Result<HashMap<String, CodexPreclaimReleases>> {
    let since = now.plus_seconds(-86_400.0).to_string();
    let mut statement = conn.prepare_cached(
        "SELECT ticket, session, revoked_at FROM cloud_tokens
         WHERE scope = 'code'
           AND used_at IS NULL
           AND revoked_at IS NOT NULL
           AND revoked_at >= ?1
           AND session IS NOT NULL",
    )?;
    let rows = statement
        .query_map(params![since], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut releases: HashMap<String, CodexPreclaimReleases> = HashMap::new();
    for (ticket, session, revoked_at) in rows {
        if !CloudSessionId::new(&session).is_ok_and(|id| id.is_codex_thread()) {
            continue;
        }
        let at = stamp(&revoked_at)?;
        releases
            .entry(ticket)
            .and_modify(|entry| {
                entry.count += 1;
                if at > entry.latest {
                    entry.latest = at;
                }
            })
            .or_insert(CodexPreclaimReleases {
                count: 1,
                latest: at,
            });
    }
    Ok(releases)
}

/// Tickets released from a Codex Cloud session (`cloud-<uuid>`) in the last 24 hours.
fn codex_released_recently(conn: &Connection, now: Timestamp) -> Result<HashSet<String>> {
    let since = now.plus_seconds(-86_400.0).to_string();
    let mut statement = conn.prepare_cached(
        "SELECT DISTINCT ticket, json_extract(change, '$.machine[0]') FROM history
         WHERE at >= ?1
           AND json_extract(change, '$.machine[0]') LIKE ?2 || '%'
           AND json_extract(change, '$.machine[1]') IS NULL",
    )?;
    let rows = statement
        .query_map(params![since, CLOUD_MACHINE_PREFIX], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(rows
        .into_iter()
        .filter(|(_, machine)| {
            machine
                .strip_prefix(CLOUD_MACHINE_PREFIX)
                .and_then(|session| CloudSessionId::new(session).ok())
                .is_some_and(|id| id.is_codex_thread())
        })
        .map(|(ticket, _)| ticket)
        .collect())
}

/// How long a ticket whose cloud launch never started is kept for a local worker. It ends, so
/// that a ticket no local worker takes is not kept off the cloud for good.
const LOCAL_FIRST_SECONDS: f64 = 2.0 * 3600.0;

/// Why the cloud leaves `ticket` to a local worker: its last Claude session was given back in the
/// last [`LOCAL_FIRST_SECONDS`] without ever trading its code, so another would probably wait for
/// a container too. A ticket that only the cloud may run (pinned to it) or that needs Linux,
/// which often only the cloud offers, is not kept from it.
pub(in crate::routes::dispatch) fn local_first(
    conn: &Connection,
    ticket: &ReadyTicket,
    now: Timestamp,
) -> Result<Option<String>> {
    if ticket.pins.machine.is_some() || ticket.needs_os == Some(Os::Linux) {
        return Ok(None);
    }
    let never_started: bool = conn.query_row(
        "SELECT EXISTS (
             SELECT 1 FROM cloud_tokens c
             WHERE c.ticket = ?1 AND c.scope = 'code' AND c.used_at IS NULL
               AND c.session LIKE 'cse!_%' ESCAPE '!' AND c.revoked_at >= ?2
               AND NOT EXISTS (SELECT 1 FROM cloud_tokens later
                               WHERE later.ticket = c.ticket AND later.scope = 'code'
                                 AND later.used_at IS NOT NULL
                                 AND later.created_at > c.created_at))",
        params![
            ticket.id.as_str(),
            now.plus_seconds(-LOCAL_FIRST_SECONDS).to_string()
        ],
        |row| row.get(0),
    )?;
    Ok(never_started.then(|| {
        format!(
            "{} waits for a local worker because its last cloud session never started",
            ticket.id
        )
    }))
}

/// The providers the launcher's ask offers sessions of: used to match waiting manual launches and
/// to decide whether automatic Codex Cloud dispatch (`codex_sessions`) may run. Defaults to
/// Claude alone for an ask without room, as every launcher asked before Codex was added.
fn launcher_providers(free: &MachineFree) -> Vec<CloudProvider> {
    free.room.as_ref().map_or_else(
        || vec![CloudProvider::Claude],
        |room| {
            room.providers
                .iter()
                .filter_map(|offer| CloudProvider::named(Some(&offer.name)))
                .collect()
        },
    )
}

/// When the session of the reservation that expires at `expires` opened: at its launch, once
/// launched, because the launch moves the expiry to its code's (`cloud_launches::hold_until`);
/// before that, `lifetime` before the expiry, when it was reserved.
fn since(expires: &str, lifetime: f64, launched: Option<&str>) -> Result<Timestamp> {
    match launched {
        Some(launched) => stamp(launched),
        None => Ok(stamp(expires)?.plus_seconds(-lifetime)),
    }
}

/// Live cloud reservations that have not yet become ticket claims.
fn reserved_sessions(conn: &Connection, now: Timestamp) -> Result<Vec<OpenCloudSession>> {
    let mut reserved = conn.prepare_cached(
        "SELECT ticket, expires_at, manual, launched_at, provider FROM reservations
         WHERE machine = ?1 AND expires_at > ?2 AND (manual = 0 OR launched_at IS NOT NULL)",
    )?;
    let reserved = reserved
        .query_map(params![CLOUD_MACHINE, now.to_string()], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, bool>(2)?,
                row.get::<_, Option<String>>(3)?,
                row.get::<_, Option<String>>(4)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut sessions = Vec::new();
    for (ticket, expires, manual, launched, provider) in reserved {
        let lifetime = if manual {
            cloud_launches::MANUAL_RESERVATION_SECONDS
        } else {
            fleet::RESERVATION_SECONDS
        };
        sessions.push(OpenCloudSession {
            ticket: parse(&ticket)?,
            account: Some(account_of_reservation(provider.as_deref())),
            provider: CloudProvider::named(provider.as_deref()).unwrap_or(CloudProvider::Claude),
            session: None,
            since: since(&expires, lifetime, launched.as_deref())?,
            contacted_at: None,
            last_post: None,
            last_progress: None,
            progress_verb: None,
            executable_commit: None,
        });
    }
    Ok(sessions)
}

/// The cloud sessions open at `now`, oldest first: live reservations for the cloud, then
/// tickets in progress on a cloud machine. A ticket the hub claimed when its session launched
/// names no session until the session's own `ignite start` records its tree, so the launcher
/// goes on watching it as a session that has not claimed (see `ignite_core::cli::cloud::watch`).
///
/// A session's last post is its latest transcript line or its latest comment on the ticket since
/// it claimed it. The hub stamps a cloud comment with the session of the work token that sent it,
/// so a comment by anyone else is not the session's post. A step its container's setup reported is
/// shown as `progress_verb`, but is neither its contact nor progress that holds its claim. A Codex thread sends no transcript
/// lines while its turn runs, so a comment may be the only sign that it is working.
pub fn open_sessions(conn: &Connection, now: Timestamp) -> Result<Vec<OpenCloudSession>> {
    let mut sessions = reserved_sessions(conn, now)?;
    let mut claimed = conn.prepare_cached(
        "SELECT t.id, t.machine, t.claimed_at,
                (SELECT max(at) FROM (
                     SELECT max(l.stored_at) AS at FROM transcript_lines l
                     WHERE l.machine = t.machine AND l.ticket = t.id
                     UNION ALL
                     SELECT max(c.at) FROM comments c
                     WHERE c.ticket = t.id AND c.at >= t.claimed_at
                       AND c.author = substr(t.machine, length(?1) + 1))),
                t.tree IS NOT NULL,
                work.progress_at, work.executable_commit,
                (SELECT max(c.used_at) FROM cloud_tokens c
                 WHERE c.scope = 'code' AND c.ticket = t.id
                   AND c.session = substr(t.machine, length(?1) + 1)),
                t.provider,
                coalesce(work.progress_verb,
                    (SELECT c.progress_verb FROM cloud_tokens c
                     WHERE c.scope = 'code' AND c.ticket = t.id
                       AND c.session = substr(t.machine, length(?1) + 1)
                     ORDER BY c.created_at DESC LIMIT 1))
         FROM tickets t
         LEFT JOIN cloud_tokens work ON work.hash = (
             SELECT c.hash FROM cloud_tokens c
             WHERE c.scope = 'work' AND c.ticket = t.id
               AND c.session = substr(t.machine, length(?1) + 1)
             ORDER BY c.progress_at DESC, c.created_at DESC LIMIT 1)
         WHERE t.status = 'in_progress' AND t.machine LIKE ?1 || '%' AND t.claimed_at IS NOT NULL",
    )?;
    let claimed = claimed
        .query_map([CLOUD_MACHINE_PREFIX], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, Option<String>>(3)?,
                row.get::<_, bool>(4)?,
                row.get::<_, Option<String>>(5)?,
                row.get::<_, Option<String>>(6)?,
                row.get::<_, Option<String>>(7)?,
                row.get::<_, Option<String>>(8)?,
                row.get::<_, Option<String>>(9)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    for row in claimed {
        let (
            ticket,
            machine,
            claimed_at,
            last_post,
            started,
            progress,
            version,
            traded,
            account,
            progress_verb,
        ) = row;
        let session = machine.strip_prefix(CLOUD_MACHINE_PREFIX);
        let provider = session
            .and_then(|id| CloudSessionId::new(id).ok())
            .map_or(CloudProvider::Claude, |id| CloudProvider::of(&id));
        sessions.push(OpenCloudSession {
            ticket: parse(&ticket)?,
            account: Some(
                account
                    .filter(|name| !name.is_empty())
                    .unwrap_or_else(|| provider.as_str().to_owned()),
            ),
            provider,
            session: session.filter(|_| started).map(str::to_owned),
            since: stamp(&claimed_at)?,
            contacted_at: traded.as_deref().map(stamp).transpose()?,
            last_post: last_post.as_deref().map(stamp).transpose()?,
            executable_commit: version.and_then(|v| ignite_core::ids::Commit::new(v).ok()),
            last_progress: progress.as_deref().map(stamp).transpose()?,
            progress_verb,
        });
    }
    sessions.sort_by_key(|session| session.since);
    Ok(sessions)
}

/// The cloud's part of the Fleet view, or `None` without a `[pool.cloud]`.
pub fn status(conn: &Connection, now: Timestamp) -> Result<Option<CloudStatus>> {
    let Some(cloud) = Routing::load(conn)?.cloud else {
        return Ok(None);
    };
    let limits = if cloud.accounts.is_empty() {
        BTreeMap::new()
    } else {
        cloud.session_limits(&fleet_settings::settings(conn)?)
    };
    let accounts = limits
        .into_iter()
        .map(|(name, limit)| (name, Some(limit)))
        .collect();
    let refusal =
        machine_asks::latest(conn, CLOUD_MACHINE)?.and_then(|ask| Some((ask.at, ask.nothing?)));
    Ok(Some(CloudStatus {
        sessions: open_sessions(conn, now)?,
        accounts,
        waiting: cloud_launches::waiting_queue(conn, CLOUD_MACHINE, now)?,
        refusal,
        // Counts over a week change slowly and take two scans of a week of history.
        misroutes: crate::dashboard::memo::kept(
            conn,
            "cloud misroutes",
            now,
            crate::dashboard::memo::Lifetime {
                fresh_s: 300.0,
                stale_s: 3600.0,
            },
            misroutes,
        )?,
    }))
}

/// Cloud claims, and cloud releases that added a `needs:` label, over the last
/// [`MISROUTE_DAYS`] days. A claim is a history entry that set a cloud machine on the ticket;
/// a misroute is a release from a cloud machine (`ignite release --needs <capability>`) that
/// added a `needs:` label.
fn misroutes(conn: &Connection, now: Timestamp) -> Result<Misroutes> {
    let since = now
        .plus_seconds(-f64::from(MISROUTE_DAYS) * 86_400.0)
        .to_string();
    let count = |sql: &str| -> Result<u32> {
        Ok(conn.query_row(sql, params![since, CLOUD_MACHINE_PREFIX], |row| row.get(0))?)
    };
    Ok(Misroutes {
        claims: count(
            "SELECT count(*) FROM history
             WHERE at >= ?1 AND json_extract(change, '$.machine[1]') LIKE ?2 || '%'",
        )?,
        releases: count(
            // A release writes the labels it adds and the machine it clears as two history
            // entries at the same moment. Each side is found in one scan of the window and the
            // two are then matched; a subquery per entry instead read every history entry of
            // the ticket, which took a second on a hub with a week of large entries.
            "WITH added AS MATERIALIZED (
                 SELECT h.ticket, h.at FROM history h
                 WHERE h.at >= ?1
                   AND EXISTS (SELECT 1 FROM json_each(json_extract(h.change, '$.labels[1]')) l
                               WHERE l.value LIKE 'needs:%'
                                 AND NOT EXISTS (
                                   SELECT 1 FROM json_each(json_extract(h.change, '$.labels[0]')) o
                                   WHERE o.value = l.value))
             ),
             cleared AS MATERIALIZED (
                 SELECT DISTINCT ticket, at FROM history
                 WHERE at >= ?1 AND json_extract(change, '$.machine[0]') LIKE ?2 || '%'
             )
             SELECT count(*) FROM added a
             WHERE EXISTS (SELECT 1 FROM cleared c WHERE c.ticket = a.ticket AND c.at = a.at)",
        )?,
    })
}

fn parse(id: &str) -> Result<TicketId> {
    id.parse()
        .map_err(|_| StoreError::Invalid(format!("bad ticket ID {id}")))
}

fn stamp(text: &str) -> Result<Timestamp> {
    text.parse()
        .map_err(|_| StoreError::Invalid(format!("bad time {text}")))
}
