//! Finds the ticket a command is doing work for before it enters the core queue, and from it
//! the command's place in the queue: agent priority for a ticket that holds master back, and
//! [`Urgency`] for an emergency's ticket, a ticket the emergency in force lets land, a rushed
//! session (see [`crate::rush`]), or a landing that has its turn (see
//! [`crate::land::turn_cores`]).
//!
//! A tip round's work before `master` moves is also placed as an emergency while `master` lags.
//! On 2026-12-09 `master` stood still for over four hours. The tip round checking the candidate
//! had every core of the tip reserve in use, so the rest of its commands waited for shared cores
//! in `tip`, below `agent`, and agents held all of them. The tip round is the only thing that
//! can end a master-lag emergency, so while the hub has a master-lag justiciar ticket open, the
//! round's commands on the tip reserve go ahead of agent and land work, and shrinking grants of
//! lower ranks give cores back for them, as for a justiciar ticket's commands.
//!
//! The commands of a repair ticket that a release train waits for are placed as an emergency
//! too, because nothing reaches `master` until that repair lands. On 2026-12-23 the commands of
//! one such repair waited over nine minutes for cores behind other tickets' commands, while its
//! train was more than an hour past its deadline. The label alone does not say that a train
//! waits, since a ticket can keep it after its train has ended, so the hub is asked.
//!
//! An open ticket that adapts such a repair to `staging` always holds up a train
//! ([`TRAIN_ADAPTATION_LABEL`]), so its label is enough. On 2026-12-23 the commands of train 33's
//! adaptation were ordinary agent work and waited about 28 minutes for cores.
//!
//! A justiciar ticket's `ignite test` or `ignite check` is an emergency only for its first 15
//! minutes, then `batch` work (`sched/runs.rs`), unless something besides the justiciar label
//! makes it one.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use ignite_core::dispatch::JUSTICIAR;
use ignite_core::ids::TicketId;
use ignite_core::protocol::Class;
use ignite_core::protocol::tickets::{
    RepairTarget, Status, TRAIN_ADAPTATION_LABEL, Ticket, TicketQuery, WholeTicket,
};
use ignite_core::time::Timestamp;
use ignite_core::traits::{Clock, CommandSpec, Hub};
use ignite_hub::upkeep::filing::SIGNATURE_KEY;
use ignite_hub::upkeep::justiciar::MASTER_LAG_SUBJECT;
use ignite_hub::upkeep::signature::Signature;
use ignite_store::hub::train::repairs;
use ignite_store::{
    local::{handles, trees},
    mirror,
};
use rusqlite::{Connection, OpenFlags};

use super::SupervisedLauncher;
use crate::adopt::HANDLE_VARIABLE;
use crate::checks::adapters::FAMILY_ENV;
use crate::handles::lock;
use crate::sched::{LONG_RUN_SECONDS, Urgency};

pub(super) struct AgentPriority {
    trees: Mutex<Connection>,
    mirror_path: PathBuf,
    mirror: Mutex<Option<Connection>>,
    hub: Arc<dyn Hub>,
    clock: Arc<dyn Clock>,
    master_lag_signature: String,
    /// When the hub was last asked whether a master-lag justiciar ticket is open, and its
    /// answer ([`AgentPriority::master_lags`]).
    master_lag: Mutex<Option<(Timestamp, bool)>>,
    /// For each train repair ticket, when the hub was last asked whether a train waits for it,
    /// and its answer ([`AgentPriority::train_waits_for`]).
    train_waits: Mutex<BTreeMap<TicketId, (Timestamp, bool)>>,
}

/// How long the hub's answer to whether `master` lags is used before it is asked again. A
/// master-lag ticket is filed after hours of lag, so a minute's delay in noticing it opened or
/// closed costs little, and a tip round's commands do not each wait on the hub.
const MASTER_LAG_RECHECK_SECONDS: f64 = 60.0;

/// How long the hub's answer to whether a train waits for a repair ticket is used before it is
/// asked again. A repair takes tens of minutes, so its commands may stay urgent for a minute
/// after the train ends, and they do not each wait on the hub.
const TRAIN_WAIT_RECHECK_SECONDS: f64 = 60.0;

/// Where one command goes in the core queue.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Placing {
    pub(super) priority_ticket: Option<TicketId>,
    pub(super) urgency: Option<Urgency>,
    /// The class to ask in instead of the command's own.
    pub(super) class: Option<Class>,
    /// For a command of a justiciar ticket's test, when the test began. It counts as `batch` once
    /// that is [`LONG_RUN_SECONDS`] ago.
    pub(super) test_began: Option<Timestamp>,
}

/// The verbs that run checks for a ticket's own session and land nothing.
const TEST_VERBS: [&str; 2] = ["test", "check"];

/// The labels of the tickets whose commands go ahead of every class but tip builds. Public
/// because the simulator (`ignite_sim`) places its commands by the same labels.
pub const EMERGENCY_LABELS: [&str; 2] = ["incident", JUSTICIAR];

impl SupervisedLauncher {
    /// Looks up the ticket a command names or the ticket that leases its tree. Read the local
    /// mirror first so a command can usually enter the queue without a hub round trip.
    #[must_use]
    pub fn with_agent_priority(
        mut self,
        trees: Connection,
        mirror_path: PathBuf,
        hub: Arc<dyn Hub>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        self.agent_priority = Some(AgentPriority {
            trees: Mutex::new(trees),
            mirror_path,
            mirror: Mutex::new(None),
            hub,
            clock,
            master_lag_signature: Signature::of_subject(MASTER_LAG_SUBJECT, JUSTICIAR).key(),
            master_lag: Mutex::new(None),
            train_waits: Mutex::default(),
        });
        self
    }
}

impl AgentPriority {
    /// Where `spec`'s command goes in the core queue. `agent` and `land` commands, the work of
    /// a ticket's own session and its landing, are placed by their ticket. They are an emergency
    /// for a repair ticket that a release train waits for, and for a repair's staging
    /// adaptation. A tip round's
    /// command on the tip reserve, which it runs before `master` moves, is an emergency while
    /// `master` lags (see the module comment). A platform sweep on the tip reserve is not: it
    /// verifies a `master` that has already moved. Other tip work, experiments and idle work keep
    /// their class. An emergency ranks above a rush, so a rushed command still reads its
    /// ticket's labels.
    pub(super) fn place(&self, spec: &CommandSpec) -> Placing {
        if spec.class == Class::Tip {
            return Placing {
                priority_ticket: None,
                urgency: (matches!(
                    spec.reserve,
                    Some(
                        ignite_core::traits::Reserve::TipBuild
                            | ignite_core::traits::Reserve::TipRound
                    )
                ) && self.master_lags())
                .then_some(Urgency::Emergency),
                ..Placing::default()
            };
        }
        if !matches!(spec.class, Class::Agent | Class::Land) {
            return Placing::default();
        }
        let row = spec
            .tree
            .as_ref()
            .and_then(|tree| trees::get(&lock(&self.trees), tree.as_str()).ok().flatten());
        let Some(id) = spec
            .ticket
            .clone()
            .or_else(|| TicketId::new(row.as_ref()?.ticket.clone()?).ok())
        else {
            return Placing::default();
        };
        let session = row.as_ref().and_then(|row| row.session.as_deref());
        let rushed = crate::rush::rushed(&lock(&self.trees), self.clock.now(), Some(&id), session);
        let turn = spec.class == Class::Land
            && crate::land::turn_cores::has_turn(&lock(&self.trees), self.clock.now(), &id);
        let ticket = self
            .mirrored(&id)
            .or_else(|| self.hub.ticket(&id).ok().map(|detail| detail.ticket))
            .filter(|ticket| ticket.status != Status::Closed);
        let labeled = |wanted: &dyn Fn(&str) -> bool| {
            ticket
                .as_ref()
                .is_some_and(|ticket| ticket.labels.iter().any(|label| wanted(label)))
        };
        let justiciar = labeled(&|label| label == JUSTICIAR);
        // An emergency for its whole length, whether or not the ticket is a justiciar's too.
        let emergency = labeled(&|label| {
            label != JUSTICIAR
                && (EMERGENCY_LABELS.contains(&label) || label == TRAIN_ADAPTATION_LABEL)
        }) || self.may_land_in_emergency(&id)
            || ticket
                .as_ref()
                .is_some_and(|ticket| self.train_waits_for(ticket));
        let test_began = (justiciar && !emergency)
            .then(|| self.test_began(spec))
            .flatten();
        if test_began.is_some_and(|began| self.clock.now().seconds_since(began) >= LONG_RUN_SECONDS)
        {
            return Placing {
                class: Some(Class::Batch),
                test_began,
                ..Placing::default()
            };
        }
        let holds = spec.class == Class::Agent
            && ticket
                .as_ref()
                .is_some_and(|ticket| holds_master(ticket, &self.master_lag_signature));
        Placing {
            priority_ticket: holds.then_some(id),
            urgency: if emergency || justiciar {
                Some(Urgency::Emergency)
            } else if rushed {
                Some(Urgency::Rush)
            } else if turn {
                Some(Urgency::Turn)
            } else {
                None
            },
            class: None,
            test_began,
        }
    }

    /// When the `ignite test` or `ignite check` that runs `spec` began, if one does and `spec`
    /// lists or runs checks. The builds such a verb needs name no family, and keep their place.
    /// The verb's row in the local database outlives the daemon, so a restart changes nothing.
    fn test_began(&self, spec: &CommandSpec) -> Option<Timestamp> {
        let variable = |wanted: &str| {
            let (_, value) = spec.env.iter().find(|(name, _)| name == wanted)?;
            Some(value.as_str())
        };
        variable(FAMILY_ENV)?;
        let row = handles::get(&lock(&self.trees), variable(HANDLE_VARIABLE)?).ok()??;
        (spec.class == Class::Agent && TEST_VERBS.contains(&row.verb.as_str()))
            .then(|| row.started_at.parse().ok())
            .flatten()
    }

    /// Whether the hub has a master-lag justiciar ticket open, asked at most once in
    /// [`MASTER_LAG_RECHECK_SECONDS`]. When the hub cannot be reached, the last answer stands.
    fn master_lags(&self) -> bool {
        let now = self.clock.now();
        let mut cached = lock(&self.master_lag);
        if let Some((asked, lags)) = *cached
            && now.seconds_since(asked) < MASTER_LAG_RECHECK_SECONDS
        {
            return lags;
        }
        if self
            .hub
            .candidate_round(&ignite_core::tipround::shared::Command::Recovery)
            .is_ok_and(|reply| reply.recovery.is_some())
        {
            *cached = Some((now, true));
            return true;
        }
        let query = TicketQuery {
            label_any: vec![JUSTICIAR.to_owned()],
            ..TicketQuery::default()
        };
        let lags = match self.hub.tickets(&query) {
            Ok(tickets) => tickets.iter().any(|ticket| {
                ticket.status != Status::Closed && is_master_lag(ticket, &self.master_lag_signature)
            }),
            Err(_) => cached.is_some_and(|(_, lags)| lags),
        };
        *cached = Some((now, lags));
        lags
    }

    /// Whether an active release train waits for `ticket` to repair it, asked at most once in
    /// [`TRAIN_WAIT_RECHECK_SECONDS`]. When the hub cannot be reached, the last answer stands.
    fn train_waits_for(&self, ticket: &Ticket) -> bool {
        if !ticket.labels.iter().any(|label| label == repairs::LABEL) {
            return false;
        }
        let now = self.clock.now();
        let last = lock(&self.train_waits).get(&ticket.id).copied();
        if let Some((asked, waits)) = last
            && now.seconds_since(asked) < TRAIN_WAIT_RECHECK_SECONDS
        {
            return waits;
        }
        let waits = match self.hub.ticket(&ticket.id) {
            Ok(detail) => matches!(detail.repair_target, RepairTarget::Active(_)),
            Err(_) => last.is_some_and(|(_, waits)| waits),
        };
        lock(&self.train_waits).insert(ticket.id.clone(), (now, waits));
        waits
    }

    /// Whether the emergency in force lets `id` land: its own ticket, or one it allows, such as
    /// the regression ticket or a recovery ticket. During the landings freeze of 2026-12-09 only
    /// the regression ticket had priority for cores, and the justiciar's fix for the failing
    /// tip check waited behind ordinary ticket work.
    fn may_land_in_emergency(&self, id: &TicketId) -> bool {
        crate::emergency::in_force_in(&lock(&self.trees), self.clock.now())
            .is_some_and(|emergency| emergency.allows(id, "land"))
    }

    fn mirrored(&self, id: &TicketId) -> Option<Ticket> {
        let mut mirror = lock(&self.mirror);
        if mirror.is_none() {
            *mirror =
                Connection::open_with_flags(&self.mirror_path, OpenFlags::SQLITE_OPEN_READ_ONLY)
                    .ok();
        }
        let row = mirror::latest(mirror.as_ref()?, id.as_str()).ok()??;
        let whole: WholeTicket = serde_json::from_str(&row.whole_json).ok()?;
        Some(whole.ticket)
    }
}

fn holds_master(ticket: &Ticket, master_lag_signature: &str) -> bool {
    ticket.labels.iter().any(|label| label == "regression")
        || is_master_lag(ticket, master_lag_signature)
}

/// Whether `ticket` is the justiciar's master-lag ticket.
fn is_master_lag(ticket: &Ticket, master_lag_signature: &str) -> bool {
    ticket.labels.iter().any(|label| label == JUSTICIAR)
        && ticket
            .metadata
            .get(SIGNATURE_KEY)
            .and_then(serde_json::Value::as_str)
            == Some(master_lag_signature)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ignite_core::fakes::{FakeClock, FakeHub};
    use ignite_core::ids::TreeId;
    use ignite_core::time::Timestamp;
    use ignite_core::traits::Reserve;
    use serde_json::json;

    /// A launcher whose local database leases `tree-01` to `FIX`, and the spec of an agent
    /// command in that tree.
    fn launcher(hub: &Arc<FakeHub>) -> (SupervisedLauncher, CommandSpec) {
        launcher_at(hub, Arc::new(FakeClock::new(Timestamp::EPOCH)))
    }

    pub(super) fn launcher_at(
        hub: &Arc<FakeHub>,
        clock: Arc<FakeClock>,
    ) -> (SupervisedLauncher, CommandSpec) {
        let db = ignite_store::local::open_in_memory().unwrap();
        trees::upsert(
            &db,
            &ignite_store::local::rows::Tree {
                id: "tree-01".to_owned(),
                path: "/trees/tree-01".to_owned(),
                kind: "ticket".to_owned(),
                state: "leased".to_owned(),
                ticket: Some("FIX".to_owned()),
                session: None,
                branch: None,
                built_commit: None,
                leased_at: None,
                last_used: None,
                owner: None,
                landing_refused_by_freeze: false,
                verifies_staging: false,
            },
        )
        .unwrap();
        let launcher = SupervisedLauncher::with_command(Vec::new(), PathBuf::new())
            .with_agent_priority(db, PathBuf::new(), hub.clone(), clock);
        let spec = CommandSpec {
            args: vec!["test".to_owned()],
            cwd: PathBuf::from("/trees/tree-01"),
            env: Vec::new(),
            class: Class::Agent,
            cores: 4,
            resources: Vec::new(),
            grows: false,
            tree: Some(TreeId::new("tree-01").unwrap()),
            ticket: None,
            hang_limit_s: None,
            reserve: None,
        };
        (launcher, spec)
    }

    pub(super) fn fix() -> TicketId {
        TicketId::new("FIX").unwrap()
    }

    pub(super) fn ticket(
        labels: &[&str],
        metadata: &serde_json::Value,
    ) -> ignite_core::protocol::tickets::TicketDetail {
        serde_json::from_value(json!({
            "id": fix(), "parent": null, "next_child": 1, "title": "Fix",
            "type": "task", "status": "in_progress", "priority": 0, "assignee": null,
            "labels": labels, "metadata": metadata, "defer_until": null, "close_reason": null,
            "created_at": "2026-11-21T00:00:00.000Z", "created_by": "test",
            "updated_at": "2026-11-21T00:00:00.000Z", "closed_at": null, "version": 1,
            "edges": [], "children": [], "ready": false, "blocked_by": [],
        }))
        .unwrap()
    }

    pub(super) fn placing(priority_ticket: Option<TicketId>, urgency: Option<Urgency>) -> Placing {
        Placing {
            priority_ticket,
            urgency,
            ..Placing::default()
        }
    }

    #[test]
    fn a_leased_tree_supplies_the_ticket_and_only_master_blockers_get_priority() {
        let hub = Arc::new(FakeHub::default());
        let (launcher, spec) = launcher(&hub);
        let priority = launcher.agent_priority.as_ref().unwrap();
        hub.insert_ticket(ticket(&[], &json!({})));
        assert_eq!(priority.place(&spec), placing(None, None));
        hub.insert_ticket(ticket(&["regression"], &json!({})));
        assert_eq!(priority.place(&spec), placing(Some(fix()), None));
        // Every justiciar ticket is an emergency; only a master-lag one holds master back.
        let emergency = Some(Urgency::Emergency);
        hub.insert_ticket(ticket(&[JUSTICIAR], &json!({})));
        assert_eq!(priority.place(&spec), placing(None, emergency));
        let master_lag = json!({SIGNATURE_KEY: priority.master_lag_signature});
        hub.insert_ticket(ticket(&[JUSTICIAR], &master_lag));
        assert_eq!(priority.place(&spec), placing(Some(fix()), emergency));
        hub.insert_ticket(ticket(&["incident"], &json!({})));
        assert_eq!(priority.place(&spec), placing(None, emergency));
        // Tip rounds keep their class whatever their ticket.
        let tip = CommandSpec {
            class: Class::Tip,
            ..spec
        };
        assert_eq!(priority.place(&tip), placing(None, None));
    }

    /// The commands of a landing that has its turn are urgent until the turn ends; the same
    /// ticket's agent commands are not.
    #[test]
    fn a_landings_commands_are_urgent_during_its_turn() {
        let hub = Arc::new(FakeHub::default());
        let clock = Arc::new(FakeClock::new(Timestamp::EPOCH));
        let (launcher, agent) = launcher_at(&hub, clock.clone());
        let priority = launcher.agent_priority.as_ref().unwrap();
        hub.insert_ticket(ticket(&[], &json!({})));
        let land = CommandSpec {
            class: Class::Land,
            ticket: Some(fix()),
            ..agent.clone()
        };
        let mark = json!({ "ticket": fix(), "until": Timestamp::EPOCH.plus_seconds(480.0) });
        ignite_store::local::pool::set_setting(
            &lock(&priority.trees),
            "landing-turn",
            Some(&mark.to_string()),
        )
        .unwrap();
        assert_eq!(priority.place(&land), placing(None, Some(Urgency::Turn)));
        assert_eq!(priority.place(&agent), placing(None, None));
        clock.advance(480.0);
        assert_eq!(priority.place(&land), placing(None, None));
    }

    /// A ticket that the emergency in force lets land gets cores as an emergency, whatever its
    /// labels, and loses that once the emergency lapses.
    #[test]
    fn a_ticket_the_emergency_lets_land_is_placed_as_an_emergency() {
        use ignite_core::ids::{MachineId, SessionId};
        use ignite_core::protocol::emergency::{Allowance, Emergency, EmergencyScope};

        let hub = Arc::new(FakeHub::default());
        let clock = Arc::new(FakeClock::new(Timestamp::EPOCH));
        let (launcher, spec) = launcher_at(&hub, clock.clone());
        let priority = launcher.agent_priority.as_ref().unwrap();
        hub.insert_ticket(ticket(&[], &json!({})));
        assert_eq!(priority.place(&spec), placing(None, None));
        let emergency = Emergency {
            ticket: TicketId::new("TJUS1").unwrap(),
            session: SessionId::new("local_j").unwrap(),
            machine: MachineId::new("m-1").unwrap(),
            declared_at: Timestamp::EPOCH,
            renewed_at: Timestamp::EPOCH,
            scope: EmergencyScope::Landings,
            allowed: vec![Allowance {
                ticket: fix(),
                verb: Some("land".to_owned()),
            }],
            until_master_holds: None,
        };
        crate::emergency::keep_in(&lock(&priority.trees), &emergency);
        let urgent = placing(None, Some(Urgency::Emergency));
        assert_eq!(priority.place(&spec), urgent);
        clock.advance(emergency.expires_at().seconds_since(Timestamp::EPOCH));
        assert_eq!(priority.place(&spec), placing(None, None));
    }

    /// The agent and landing commands of a repair that a release train waits for get cores before
    /// a landing and another ticket's command that asked first. Once the train no longer waits,
    /// they are ordinary, though the ticket is still open and keeps its label.
    #[test]
    fn a_train_repairs_commands_get_cores_first_until_the_train_ends() {
        use crate::sched::{GrantRequest, Ledger, Limits};
        use ignite_core::protocol::hub::TrainRepairTarget;
        use ignite_core::tipround::shared::train::{Pin, TrainId};

        let hub = Arc::new(FakeHub::default());
        let clock = Arc::new(FakeClock::new(Timestamp::EPOCH));
        let (launcher, agent) = launcher_at(&hub, clock.clone());
        let priority = launcher.agent_priority.as_ref().unwrap();
        let land = CommandSpec {
            class: Class::Land,
            ..agent.clone()
        };
        let request = |class, placing: Placing| GrantRequest {
            class,
            cores: 4,
            resources: Vec::new(),
            memory_mb: None,
            shrinks: false,
            grows: false,
            cores_file: None,
            reserve: None,
            priority_ticket: placing.priority_ticket,
            urgency: placing.urgency,
            run: false,
            beside: None,
        };
        // Whether each of the repair's commands is the one that gets a machine's only room when
        // another landing and another agent command are already waiting for it.
        let goes_first = || {
            [&agent, &land].map(|spec| {
                let mut ledger = Ledger::new(Limits {
                    cores: 4,
                    reserved: 0,
                    tip_build: 0,
                    floor: ignite_core::capacity::Floor::default(),
                    one_session: false,
                    resources: BTreeMap::new(),
                });
                let now = clock.now();
                ledger.enqueue(request(Class::Land, Placing::default()), now);
                ledger.enqueue(request(Class::Agent, Placing::default()), now);
                let repair = ledger.enqueue(request(spec.class, priority.place(spec)), now);
                let granted = ledger.step(now).granted;
                granted.first().is_some_and(|grant| grant.id == repair)
            })
        };

        let mut repair = ticket(&[repairs::LABEL], &json!({}));
        repair.repair_target = RepairTarget::Active(TrainRepairTarget {
            pin: Pin {
                train: TrainId(7),
                generation: 1,
                head: "bbbb".parse().unwrap(),
            },
            source: None,
            defer_at: Timestamp::EPOCH.plus_seconds(7200.0),
        });
        hub.insert_ticket(repair.clone());
        assert_eq!(goes_first(), [true, true]);

        for ended in [RepairTarget::Inactive, RepairTarget::Ordinary] {
            repair.repair_target = ended;
            hub.insert_ticket(repair.clone());
            clock.advance(TRAIN_WAIT_RECHECK_SECONDS);
            assert_eq!(goes_first(), [false, false]);
            assert_eq!(priority.place(&agent), placing(None, None));
        }
    }

    /// Trains wait for the staging adaptation of a repair as long as its ticket is open.
    #[test]
    fn an_open_adaptations_commands_and_landing_are_urgent() {
        for (status, urgency) in [
            (Status::InProgress, Some(Urgency::Emergency)),
            (Status::Closed, None),
        ] {
            let hub = Arc::new(FakeHub::default());
            let (launcher, agent) = launcher(&hub);
            let priority = launcher.agent_priority.as_ref().unwrap();
            let mut adaptation = ticket(&[TRAIN_ADAPTATION_LABEL], &json!({}));
            adaptation.ticket.status = status;
            hub.insert_ticket(adaptation);
            let land = CommandSpec {
                class: Class::Land,
                ..agent.clone()
            };
            for spec in [&agent, &land] {
                assert_eq!(priority.place(spec), placing(None, urgency));
            }
        }
    }

    /// A rush on the tree's ticket places its commands, and its landing's, as a rush.
    #[test]
    fn a_rushed_tickets_commands_and_landing_are_rushed() {
        let hub = Arc::new(FakeHub::default());
        let (launcher, spec) = launcher(&hub);
        let priority = launcher.agent_priority.as_ref().unwrap();
        hub.insert_ticket(ticket(&[], &json!({})));
        let session = ignite_core::ids::SessionId::new("local_r").unwrap();
        crate::rush::start(
            &lock(&priority.trees),
            Timestamp::EPOCH,
            &session,
            Some(fix()),
        )
        .unwrap();
        assert_eq!(priority.place(&spec), placing(None, Some(Urgency::Rush)));
        let landing = CommandSpec {
            class: Class::Land,
            tree: None,
            ticket: Some(fix()),
            ..spec
        };
        assert_eq!(priority.place(&landing), placing(None, Some(Urgency::Rush)));
    }

    /// A tip round's commands before `master` moves, those on the tip reserve, are an
    /// emergency only while a master-lag justiciar ticket is open. The hub is asked again once
    /// its last answer is a minute old.
    #[test]
    fn a_tip_rounds_reserved_commands_are_an_emergency_only_while_master_lags() {
        let hub = Arc::new(FakeHub::default());
        let clock = Arc::new(FakeClock::new(Timestamp::EPOCH));
        let (launcher, spec) = launcher_at(&hub, clock.clone());
        let priority = launcher.agent_priority.as_ref().unwrap();
        let round = CommandSpec {
            class: Class::Tip,
            reserve: Some(Reserve::TipRound),
            ..spec.clone()
        };
        let after_move = CommandSpec {
            class: Class::Tip,
            ..spec
        };
        // A justiciar ticket about something else is not master lag.
        hub.insert_ticket(ticket(&[JUSTICIAR], &json!({})));
        assert_eq!(priority.place(&round), placing(None, None));

        let master_lag = json!({SIGNATURE_KEY: priority.master_lag_signature});
        let mut lag = ticket(&[JUSTICIAR], &master_lag);
        hub.insert_ticket(lag.clone());
        // The hub's answer of a moment ago still stands.
        assert_eq!(priority.place(&round), placing(None, None));
        clock.advance(MASTER_LAG_RECHECK_SECONDS);
        let emergency = Some(Urgency::Emergency);
        assert_eq!(priority.place(&round), placing(None, emergency));
        for build in [Reserve::TipBuild, Reserve::TipRound] {
            let reserved = CommandSpec {
                reserve: Some(build),
                ..round.clone()
            };
            assert_eq!(priority.place(&reserved), placing(None, emergency));
        }
        // Tip work after `master` moves keeps its class, and so does an overdue platform sweep.
        assert_eq!(priority.place(&after_move), placing(None, None));
        let sweep = CommandSpec {
            reserve: Some(Reserve::Sweep),
            ..round.clone()
        };
        assert_eq!(priority.place(&sweep), placing(None, None));

        lag.ticket.status = Status::Closed;
        hub.insert_ticket(lag);
        clock.advance(MASTER_LAG_RECHECK_SECONDS);
        assert_eq!(priority.place(&round), placing(None, None));
    }
    #[test]
    fn a_live_candidate_has_priority_until_an_exact_prefix_contains_it() {
        use crate::testhub::SpyHub;
        use ignite_core::config::Os;
        use ignite_core::tipround::shared::{Command, Policy};
        use ignite_store::hub::candidate_round;
        let hub = Arc::new(FakeHub::default());
        let clock = Arc::new(FakeClock::new(Timestamp::EPOCH));
        let (mut launcher, mut spec) = launcher_at(&hub, clock.clone());
        let priority = launcher.agent_priority.as_mut().unwrap();
        let mut policy = Policy::default();
        policy.candidate.enabled = true;
        policy.candidate.revert_first = true;
        policy.candidate.landings = 1;
        policy
            .candidate
            .canonical_hosts
            .insert(Os::Linux, "verifier".into());
        let mut db = ignite_store::hub::open_in_memory().unwrap();
        candidate_round::publish(&db, &policy).unwrap();
        let commit = ignite_core::ids::Commit::new("bbbb").unwrap();
        candidate_round::accept(&db, &commit, clock.now(), false).unwrap();
        candidate_round::apply(
            &mut db,
            &Command::Poll {
                master: "aaaa".parse().unwrap(),
                staging: commit.clone(),
                history: vec![commit],
                platform: Os::Linux,
                built: None,
                revert: false,
            },
            clock.now(),
        )
        .unwrap();
        let store = Arc::new(Mutex::new(db));
        priority.hub = Arc::new(SpyHub::new(hub).with_candidates(store.clone()));
        spec.class = Class::Tip;
        spec.reserve = Some(Reserve::TipRound);
        assert_eq!(
            priority.place(&spec),
            placing(None, Some(Urgency::Emergency))
        );
        lock(&store)
            .execute(
                "INSERT INTO promoted_commits(commit_sha,prefix_sha,promoted_at)
             VALUES('bbbb','cccc',?1)",
                [clock.now().to_string()],
            )
            .unwrap();
        clock.advance(MASTER_LAG_RECHECK_SECONDS);
        assert_eq!(priority.place(&spec), placing(None, None));
    }
}

#[cfg(test)]
#[path = "priority_long_tests.rs"]
mod long_tests;
