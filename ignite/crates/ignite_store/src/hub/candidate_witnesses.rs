//! A ticket can reopen and record a different landing. Each receipt keeps the
//! obligations of its own commit until the promoted prefix includes it.

use super::{
    BTreeSet, CheckName, Commit, Connection, KEY, Result, State, StoreError, Timestamp, meta,
    params,
};

/// Record the witnesses in the landing transaction. A duplicate report can
/// add a witness but cannot lose an earlier one.
pub fn accept_catches(
    conn: &Connection,
    commit: &Commit,
    checks: &[CheckName],
    now: Timestamp,
) -> Result<()> {
    if checks.is_empty() {
        return Ok(());
    }
    let mut previous = required(conn, std::slice::from_ref(commit))?;
    let count = previous.len();
    previous.extend(checks.iter().cloned());
    if count == previous.len() {
        return Ok(());
    }
    let text = serde_json::to_string(&previous).map_err(|e| StoreError::Invalid(e.to_string()))?;
    if conn.execute(
        "UPDATE candidate_receipts SET displaced_catches=?2 WHERE commit_sha=?1",
        params![commit.as_str(), text],
    )? != 1
    {
        return Err(StoreError::Invalid(
            "no receipt for displaced checks".into(),
        ));
    }
    // A push can reach the branch before its report arrives. Invalidate the
    // attempts that started without its requirements, preserving their CPU debt.
    if let Some(mut state) = meta::get::<State>(conn, KEY)?
        && state.status.pinned.is_some()
        && state.pin_history.contains(commit)
    {
        if let Some(pin) = &state.train_pin {
            let cause = format!(
                "the landing {commit} reported displaced catches the train must pass: {}",
                checks
                    .iter()
                    .map(CheckName::as_str)
                    .collect::<Vec<_>>()
                    .join(", ")
            );
            crate::hub::train::invalidate(conn, pin, &cause, now)?;
            conn.execute("DELETE FROM meta WHERE key=?1", [KEY])?;
            return Ok(());
        }
        state.attempts.clear();
        state.uncached_passes.clear();
        state.waiting_on_peers.clear();
        state.status.completed.clear();
        meta::put(conn, KEY, &state)?;
    }
    Ok(())
}

pub(in crate::hub) fn required(
    conn: &Connection,
    commits: &[Commit],
) -> Result<BTreeSet<CheckName>> {
    let history = serde_json::to_string(commits).map_err(|e| StoreError::Invalid(e.to_string()))?;
    let mut select = conn.prepare_cached(
        "SELECT r.displaced_catches FROM json_each(?1) h
         JOIN candidate_receipts r ON r.commit_sha=h.value
         WHERE r.displaced_catches IS NOT NULL",
    )?;
    let mut result = BTreeSet::new();
    for row in select.query_map([history], |row| row.get::<_, String>(0))? {
        result.extend(
            serde_json::from_str::<Vec<CheckName>>(&row?)
                .map_err(|e| StoreError::Invalid(e.to_string()))?,
        );
    }
    Ok(result)
}

pub(super) fn for_attempt(conn: &Connection, state: &State) -> Result<BTreeSet<CheckName>> {
    let mut checks = required(conn, &state.pin_history)?;
    checks.extend(crate::hub::audits::graduates(conn, &state.pin_history)?);
    if let Some(pin) = &state.train_pin {
        checks.extend(crate::hub::train::repairs::displaced(conn, pin.train)?);
    }
    Ok(checks)
}

pub(super) fn prefix(history: &[Commit], commit: &Commit) -> Vec<Commit> {
    history
        .iter()
        .take_while(|sha| *sha != commit)
        .cloned()
        .chain(std::iter::once(commit.clone()))
        .collect()
}
