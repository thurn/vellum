//! A train whose cut holds two landings in a row by one ticket.

use super::*;
use ignite_core::tipround::shared::train::BranchDisposition;

const AGAIN: &str = "cccc002";
const UNDO: &str = "eeee004";

/// Release train 31 held two landings in a row by one ticket, which a regression had reopened
/// between them. The verifier joined them into one landing that spanned two receipts, so on
/// 2026-12-23 it refused every attribution of the train's failures.
#[test]
fn a_failure_is_attributed_to_the_second_of_two_landings_in_a_row_by_one_ticket() {
    let fleet = Fleet::new();
    let (first, second) = (commit(CUT), commit(AGAIN));
    fleet.land(AGAIN, false);
    let work = &fleet.world.work;
    work.add_commit(CUT, &["src/a"]);
    work.add_commit(AGAIN, &["src/a"]);
    fleet.world.record_landing("TK.1", &[CUT]);
    fleet.world.record_landing("TK.1", &[AGAIN]);
    let landed = |sha: &str| serde_json::json!({"commits":[sha],"files":[],"note":""});
    {
        let conn = fleet.db.lock().unwrap();
        conn.execute(
            "INSERT INTO tickets(id,title,status,created_at,created_by,updated_at,version,landed_at,landed,acceptance_id)
             VALUES ('TK.1','test','closed',?1,'agent',?1,1,?1,?2,'TK.1')",
            rusqlite::params![NOW.to_string(), landed(AGAIN).to_string()],
        )
        .unwrap();
        let change = serde_json::json!({
            "landed": [null, landed(CUT)], "landed_at": [null, NOW.to_string()]
        });
        conn.execute(
            "INSERT INTO history(ticket,seq,actor,at,change) VALUES ('TK.1',1,'agent',?1,?2)",
            rusqlite::params![NOW.to_string(), change.to_string()],
        )
        .unwrap();
    }
    let failed = check("a", 'a');
    work.set_checks(&second, vec![failed.clone()]);
    work.set_outcome(&second, &failed.check, Outcome::Fail);
    assert!(matches!(fleet.recover(), TipOutcome::Failed { .. }));
    fleet.peer().verify(&fleet.windows, &second).unwrap();
    let train = fleet.active().pin.train;
    let groups = journal::groups(&fleet.db.lock().unwrap(), train).unwrap();
    assert_eq!(
        groups.iter().map(|g| &g.receipt).collect::<Vec<_>>(),
        [&first, &second]
    );
    work.histories
        .lock()
        .unwrap()
        .insert((first.clone(), second.clone()), vec![second.clone()]);
    fleet.world.clock.advance(7200.);
    fleet.clean(UNDO);

    assert_eq!(fleet.recover(), TipOutcome::Recovered);

    let decision = fleet.decisions().remove(0);
    assert_eq!(decision.source, second);
    assert_eq!(decision.evidence, [failed.key]);
    assert_eq!(decision.train, BranchDisposition::Removed(commit(UNDO)));
}
