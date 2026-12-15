use super::*;
use crate::routes::dispatch::tests::{claim, post, release, share_providers};
use serde_json::json;

/// The owner gives the incident back until the original deadline. The new
/// candidate includes the repair, but its verifier still owes other checks.
pub(in crate::upkeep) fn replacement(now: Timestamp, fix: &str) -> (Connection, String) {
    let mut conn = hub();
    share_providers(&mut conn, &["claude"]);
    pin(&mut conn, &["bbbb"], now);
    block_with(&mut conn, "bbbb", failed_check("unit:socket"), now);
    let id = Upkeep::new(None)
        .unwrap()
        .pass(&mut conn, now)
        .unwrap()
        .tickets_filed
        .remove(0);
    assert_eq!(post(&mut conn, "/claims", &claim(&id, "owner"), now).0, 200);
    let mut request = release(&id, "owner");
    request["hold"] = json!({"until": now.plus_seconds(STALE)});
    assert_eq!(post(&mut conn, "/release", &request, now).0, 200);
    let reg = open_regression(&mut conn, "unit:socket", now);
    land_regression(&conn, &reg, fix, now.plus_seconds(30.));
    pin(&mut conn, &["bbbb", "cccc", "dddd"], now.plus_seconds(60.));
    (conn, id)
}

pub(super) fn land_regression(conn: &Connection, reg: &str, fix: &str, now: Timestamp) {
    conn.execute(
        "UPDATE tickets SET status='closed', closed_at=?1, landed_at=?1, landed=?2 WHERE id=?3",
        params![
            now.to_string(),
            json!({"commits":[fix],"files":[],"note":"repair"}).to_string(),
            reg
        ],
    )
    .unwrap();
    conn.execute(
        "UPDATE regressions SET state='fixed', platform='linux' WHERE ticket=?1",
        [reg],
    )
    .unwrap();
}

pub(in crate::upkeep) fn pass_check(
    conn: &Connection,
    sha: &str,
    check: &str,
    platform: &str,
    now: Timestamp,
) {
    conn.execute(
        "INSERT INTO records(machine,verb,class,queued_s,wall_s,cpu_s,peak_mb,outcome,commit_sha,ignite,at)
         VALUES ('m-1','tip','tip',0,1,1,2,'pass',?1,'test',?2)",
        params![sha, now.to_string()],
    ).unwrap();
    conn.execute(
        "INSERT INTO results(check_name,hash,platform,outcome,machine,record,at,last_lookup)
         VALUES (?1,?2,?3,'pass','m-1',?4,?5,?5)",
        params![
            check,
            sha,
            platform,
            conn.last_insert_rowid(),
            now.to_string()
        ],
    )
    .unwrap();
}
