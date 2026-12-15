//! The `container_failures` table: checks that failed in a cloud session's container but passed
//! on a fleet machine at the same commit with the same inputs. The hub learns this when a cloud
//! landing asks it to corroborate a failure at its `staging` baseline and a fleet result passes
//! (`ignite_hub::routes::checks::baseline`). `ignite ledger --cloud` lists them under each
//! landing, so a check the container breaks is seen before it costs more gates.

use rusqlite::{Connection, params};

use ignite_core::time::Timestamp;

use crate::Result;

/// One check that failed only in the container.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContainerFailure {
    pub check: String,
    pub commit: String,
}

/// Records that `check` failed in `session`'s container at `commit` and passed on the fleet. A
/// second report of the same check and commit for the ticket keeps the first.
pub fn record(
    conn: &Connection,
    ticket: &str,
    session: &str,
    failure: &ContainerFailure,
    at: Timestamp,
) -> Result<()> {
    conn.execute(
        "INSERT OR IGNORE INTO container_failures (ticket, check_name, commit_sha, session, at)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            ticket,
            failure.check,
            failure.commit,
            session,
            at.to_string()
        ],
    )?;
    Ok(())
}

/// The checks that failed only in a container while working `ticket`, oldest first.
pub fn for_ticket(conn: &Connection, ticket: &str) -> Result<Vec<ContainerFailure>> {
    let mut statement = conn.prepare(
        "SELECT check_name, commit_sha FROM container_failures WHERE ticket = ?1
         ORDER BY at, check_name",
    )?;
    let rows = statement.query_map([ticket], |row| {
        Ok(ContainerFailure {
            check: row.get(0)?,
            commit: row.get(1)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// The checks that failed only in a container while `session` worked `ticket` during
/// `[claimed_at, landed_at]`, oldest first. When `session` or `claimed_at` is `None` (a legacy
/// ticket row), that bound is omitted.
pub fn for_landing(
    conn: &Connection,
    ticket: &str,
    session: Option<&str>,
    claimed_at: Option<&str>,
    landed_at: &str,
) -> Result<Vec<ContainerFailure>> {
    let mut statement = conn.prepare(
        "SELECT check_name, commit_sha FROM container_failures
         WHERE ticket = ?1
           AND (?2 IS NULL OR session = ?2)
           AND (?3 IS NULL OR julianday(at) >= julianday(?3))
           AND julianday(at) <= julianday(?4)
         ORDER BY at, check_name",
    )?;
    let rows = statement.query_map(params![ticket, session, claimed_at, landed_at], |row| {
        Ok(ContainerFailure {
            check: row.get(0)?,
            commit: row.get(1)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

#[cfg(test)]
mod tests {
    use rusqlite::params;

    use super::{ContainerFailure, for_landing, for_ticket, record};

    #[test]
    fn a_ticket_lists_each_container_failure_once() {
        let conn = crate::hub::open_in_memory().unwrap();
        let failure = ContainerFailure {
            check: "ui:overlap".to_owned(),
            commit: "8c1f2ab".to_owned(),
        };
        let at = "2026-12-13T18:00:00Z".parse().unwrap();
        record(&conn, "T1", "cse_1", &failure, at).unwrap();
        record(&conn, "T1", "cse_2", &failure, at).unwrap();
        assert_eq!(for_ticket(&conn, "T1").unwrap(), vec![failure]);
        assert!(for_ticket(&conn, "T2").unwrap().is_empty());
    }

    #[test]
    fn for_landing_scopes_by_session_and_claim_interval() {
        let conn = crate::hub::open_in_memory().unwrap();
        let old = ContainerFailure {
            check: "ui:old".to_owned(),
            commit: "1111111".to_owned(),
        };
        let same_session_old = ContainerFailure {
            check: "ui:stale".to_owned(),
            commit: "2222222".to_owned(),
        };
        let current = ContainerFailure {
            check: "ui:new".to_owned(),
            commit: "3333333".to_owned(),
        };
        record(
            &conn,
            "T1",
            "cse_1",
            &old,
            "2026-12-13T10:00:00Z".parse().unwrap(),
        )
        .unwrap();
        record(
            &conn,
            "T1",
            "cse_2",
            &same_session_old,
            "2026-12-13T11:00:00Z".parse().unwrap(),
        )
        .unwrap();
        record(
            &conn,
            "T1",
            "cse_2",
            &current,
            "2026-12-13T13:00:00Z".parse().unwrap(),
        )
        .unwrap();

        assert_eq!(
            for_landing(
                &conn,
                "T1",
                Some("cse_2"),
                Some("2026-12-13T12:00:00Z"),
                "2026-12-13T14:00:00Z",
            )
            .unwrap(),
            vec![current]
        );
    }

    #[test]
    fn for_landing_uses_the_primary_key_lookup() {
        let conn = crate::hub::open_in_memory().unwrap();
        let mut statement = conn
            .prepare(
                "EXPLAIN QUERY PLAN
                 SELECT check_name, commit_sha FROM container_failures
                 WHERE ticket = ?1
                   AND (?2 IS NULL OR session = ?2)
                   AND (?3 IS NULL OR julianday(at) >= julianday(?3))
                   AND julianday(at) <= julianday(?4)
                 ORDER BY at, check_name",
            )
            .unwrap();
        let details: Vec<String> = statement
            .query_map(
                params![
                    "T1",
                    Some("cse_1"),
                    Some("2026-12-13T12:00:00Z"),
                    "2026-12-13T14:00:00Z"
                ],
                |row| row.get::<_, String>(3),
            )
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap();
        assert!(
            details
                .iter()
                .any(|d| d.contains("SEARCH container_failures USING PRIMARY KEY")),
            "{details:?}"
        );
    }
}
