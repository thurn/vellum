//! A ticket reopened after it landed lands again, and the hub keeps only the latest landing on
//! the ticket. The train still owes each earlier landing's commits to that landing.

use super::*;

/// On Dec 18 a ticket landed at 8:42 AM Pacific, was reopened by a regression and landed again
/// at 9:42 AM and 10:04 AM. Every cut after that failed with "a staging commit has no landing
/// report", because the first two landings' commits had no current owner, and master stopped.
#[test]
fn a_cut_keeps_the_commits_of_a_ticket_that_landed_again() {
    let mut conn = hub::open_in_memory().unwrap();
    setup(&conn);
    send(&mut conn, &linux(), poll(Os::Linux, "aaaa", &[]), NOW).unwrap();
    let again = NOW.plus_seconds(3600.0);
    let at = NOW.plus_seconds(7.0 * 3600.0);
    // The receipt for "bbbb" was accepted at NOW by `setup`; the second landing's at `again`.
    conn.execute(
        "INSERT INTO tickets(id,title,status,created_at,created_by,updated_at,version,landed_at,landed,acceptance_id)
         VALUES ('T1','test','closed',?1,'agent',?2,3,?2,?3,'T1')",
        params![NOW.to_string(), again.to_string(), json!({"commits":["cccc"]}).to_string()],
    )
    .unwrap();
    let first = json!({"commits": ["bbba", "bbbb"]});
    let second = json!({"commits": ["cccc"]});
    for (seq, when, change) in [
        (
            1,
            NOW,
            json!({"landed": [null, first], "landed_at": [null, NOW.to_string()]}),
        ),
        (
            2,
            again,
            json!({"landed": [first, second], "landed_at": [NOW.to_string(), again.to_string()]}),
        ),
    ] {
        conn.execute(
            "INSERT INTO history(ticket,seq,actor,at,change) VALUES ('T1',?1,'agent',?2,?3)",
            params![seq, when.to_string(), change.to_string()],
        )
        .unwrap();
    }
    accept(&conn, &sha("cccc"), again, false).unwrap();

    let result = send(
        &mut conn,
        &linux(),
        poll(Os::Linux, "aaaa", &["bbba", "bbbb", "cccc"]),
        at,
    )
    .unwrap();

    assert_eq!(result.status.active.unwrap().cut, sha("cccc"));
    assert_eq!(result.groups[0].commits, [sha("bbba"), sha("bbbb")]);
    assert_eq!(result.groups[1].commits, [sha("cccc")]);
    assert!(result.groups.iter().all(|g| g.tickets.len() == 1));
}
