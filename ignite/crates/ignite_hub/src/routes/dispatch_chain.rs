//! A worker can continue one lane only within its assigned capacity.
use super::{
    Budget, Candidate, Connection, DispatchPressure, MachineId, MachineState, Reservation, Result,
    SessionId, Snapshot, Timestamp, capacity, dispatch, fleet, fleet_settings, held, history,
    landed_files, mix, pins, reserve,
};

/// Lane hand-offs can start ordinary work, so only an Active machine can continue a chain, and
/// no pause of every machine may hold.
pub(in crate::routes::dispatch) fn chain_machine(
    conn: &Connection,
    machine: &MachineId,
    now: Timestamp,
) -> Result<Option<String>> {
    let name = fleet::name_of(conn, machine.as_str())?.unwrap_or_else(|| machine.to_string());
    let active = fleet_settings::settings(conn)?.machine(&name).state == MachineState::Active;
    Ok((active && fleet::fleet_pause(conn, now)? == fleet::FleetPause::None).then_some(name))
}

/// The next ready ticket of the `lane:` chain `lane`, reserved for the session that finished
/// the previous one, or `None`. A chain's next ticket skips the dispatch order and the share,
/// but not a pause or the rules of which tickets are offered.
pub(in crate::routes::dispatch) fn chain_next(
    conn: &Connection,
    lane: &str,
    machine: &MachineId,
    session: &SessionId,
    provider: Option<&str>,
    now: Timestamp,
    pressure: Option<&DispatchPressure>,
) -> Result<Option<Reservation>> {
    candidate_for_chain(
        conn,
        (lane, None),
        machine,
        session,
        provider,
        now,
        pressure,
    )?
    .map(|c| reserve(conn, machine, c, now))
    .transpose()
}

pub(in crate::routes::dispatch) fn candidate_for_chain(
    conn: &Connection,
    (lane, parent): (&str, Option<&ignite_core::ids::TicketId>),
    machine: &MachineId,
    session: &SessionId,
    provider: Option<&str>,
    now: Timestamp,
    pressure: Option<&DispatchPressure>,
) -> Result<Option<Candidate>> {
    let Some(name) = chain_machine(conn, machine, now)? else {
        return Ok(None);
    };
    let mut snapshot = Snapshot::load(conn, now)?;
    // A repair outside the lane can still need this machine's last build slot.
    let landed = landed_files(conn)?;
    let stall_reserve =
        held::stall_reserve_for_machine(conn, machine.as_str(), &snapshot, &landed, now)?;
    if let Some(parent) = parent {
        snapshot
            .ready
            .retain(|id| id.parent().as_ref() == Some(parent));
    }
    let history = history(conn, machine.as_str())?;
    let ready = snapshot.ready_tickets(conn, &history, &landed, now, None);
    // A room-based claim records its provider even if the daemon has not yet
    // reported the session. Older claims may still need the heartbeat's worker row.
    let app = match provider {
        Some(provider) => provider.to_owned(),
        None => fleet::workers(conn, machine.as_str())?
            .into_iter()
            .find(|worker| worker.session == session.as_str())
            .map(|worker| worker.app)
            .unwrap_or_default(),
    };
    let Some(next) = dispatch::chain_next(lane, &ready) else {
        return Ok(None);
    };
    if super::super::adaptive::blocks_chain(conn, next, machine.as_str(), now)?
        || !pins::allows_continuation(conn, next, machine, &name, &app)?
    {
        return Ok(None);
    }
    if mix::continuation_blocked(conn, machine.as_str(), &app, next, now)? {
        return Ok(None);
    }
    let admit_cores = if pressure.and_then(|p| p.shared_cores).is_none() {
        ignite_store::hub::capacity::for_machine(conn, machine.as_str(), now)?
            .map(|(_, report)| report.admit_cores)
            .filter(|cores| *cores > 0.0)
    } else {
        None
    };
    let capacity = capacity::read(
        conn,
        machine.as_str(),
        &history,
        &landed,
        now,
        &snapshot.requirements,
        Budget::new(pressure, admit_cores, now).with_stall_reserve(stall_reserve),
    )?;
    if capacity.budget.blocked(next, &name).is_some() {
        return Ok(None);
    }
    let candidate = Candidate {
        ticket: next.id.clone(),
        kind: next.kind,
        session: Some(session.clone()),
        provider: (!app.is_empty()).then_some(app),
        master_blocker: held::holds_master(next),
        build_limit: capacity.budget.build_limit(),
    };
    Ok(Some(candidate))
}
