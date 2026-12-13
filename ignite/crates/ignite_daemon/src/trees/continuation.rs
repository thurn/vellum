//! A lease can outlive its daemon. Keep one small record per tree and
//! require the same lease timestamp and session before using it again.
use ignite_core::ids::{Commit, SessionId, TicketId, TreeId};
use ignite_core::protocol::hub::StackRequest;
use ignite_core::traits::{Error, Result};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Lease {
    pub bundle: bool,
    pub stack: Option<Stack>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Stack {
    pub request: StackRequest,
    pub leased_at: String,
    pub parent_branch: String,
    pub child: TicketId,
    pub child_branch: String,
    pub base: Commit,
    pub phase: Phase,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Phase {
    Starting,
    Running,
    Paused,
    Repair,
    Ready,
}

fn invalid(e: impl std::fmt::Display) -> Error {
    Error::Invalid(format!("Reading the ticket lease failed. {e}"))
}

pub(crate) fn pending(branch: &str) -> bool {
    branch.starts_with("stack:") && !branch.starts_with("stack:ready:")
}

pub fn load(db: &Connection, tree: &TreeId) -> Result<Lease> {
    let value:Option<String>=db.query_row("SELECT json_extract(m.value,'$.data') FROM trees t
      JOIN meta m ON m.key='continued/'||t.id
      WHERE t.id=?1 AND t.state='leased' AND (branch LIKE 'bundle:%' OR branch LIKE 'stack:%') AND json_extract(m.value,'$.session')=t.session
        AND json_extract(m.value,'$.ticket')=t.ticket AND json_extract(m.value,'$.at') IS t.leased_at",
        [tree.as_str()],|r|r.get(0)).optional().map_err(invalid)?;
    if let Some(raw) = value {
        return serde_json::from_str(&raw).map_err(invalid);
    }
    let marked:bool=db.query_row("SELECT EXISTS(SELECT 1 FROM trees WHERE state='leased' AND id=?1 AND (branch LIKE 'bundle:%' OR branch LIKE 'stack:%'))",[tree.as_str()],|r|r.get(0)).map_err(invalid)?;
    if marked {
        return Err(Error::Conflict(
            "Missing or stale continuation for this lease".into(),
        ));
    }
    Ok(Lease::default())
}

pub(crate) fn save(
    db: &Connection,
    tree: &TreeId,
    session: &SessionId,
    ticket: &TicketId,
    data: &Lease,
) -> Result<()> {
    let raw = serde_json::to_string(data).map_err(invalid)?;
    let changed=db.execute("INSERT OR REPLACE INTO meta(key,value)
        SELECT 'continued/'||id,json_object('session',session,'ticket',ticket,'at',leased_at,'data',json(?4)) FROM trees
        WHERE id=?1 AND session=?2 AND ticket=?3 AND state='leased'",
        params![tree.as_str(),session.as_str(),ticket.as_str(),raw]).map_err(invalid)?;
    if changed != 1 {
        return Err(Error::Conflict("The ticket lease changed".into()));
    }
    Ok(())
}

// If the daemon stops after sending a reservation, the hub may have
// assigned companions even if the worker never saw the reply. Until
// the claim is replayed, the branch deliberately cannot be landed.
pub(crate) fn guard(
    db: &Connection,
    tree: &TreeId,
    session: &SessionId,
    ticket: &TicketId,
) -> Result<()> {
    let rows = db
        .execute(
            "UPDATE trees SET branch='stack:claim:'||branch WHERE id=?1 AND session=?2
        AND ticket=?3 AND state='leased' AND branch IS NOT NULL AND instr(branch,':')=0",
            params![tree.as_str(), session.as_str(), ticket.as_str()],
        )
        .map_err(invalid)?;
    if rows != 1 {
        return Err(Error::Conflict(
            "The reservation needs a current ticket checkout".into(),
        ));
    }
    Ok(())
}

pub(crate) fn finish_claim(
    db: &Connection,
    tree: &TreeId,
    session: &SessionId,
    ticket: &TicketId,
) -> Result<()> {
    db.execute(
        "UPDATE trees SET branch=substr(branch,13) WHERE id=?1 AND session=?2
        AND ticket=?3 AND state='leased' AND branch LIKE 'stack:claim:%'",
        params![tree.as_str(), session.as_str(), ticket.as_str()],
    )
    .map_err(invalid)?;
    Ok(())
}

pub(crate) fn claim_bundle(
    db: &Connection,
    tree: &TreeId,
    session: &SessionId,
    ticket: &TicketId,
) -> Result<()> {
    let tx = db.unchecked_transaction().map_err(invalid)?;
    finish_claim(&tx, tree, session, ticket)?;
    save(
        &tx,
        tree,
        session,
        ticket,
        &Lease {
            bundle: true,
            stack: None,
        },
    )?;
    tx.execute(
        "UPDATE trees SET branch='bundle:'||branch WHERE id=?1 AND branch NOT LIKE 'bundle:%'",
        [tree.as_str()],
    )
    .map_err(invalid)?;
    tx.commit().map_err(invalid)
}

impl super::Trees {
    pub(crate) fn lease_stamp(&self, tree: &TreeId) -> Result<String> {
        self.lock()
            .db
            .query_row(
                "SELECT leased_at FROM trees WHERE id=?1 AND state='leased'",
                [tree.as_str()],
                |r| r.get(0),
            )
            .map_err(invalid)
    }

    pub(crate) fn continuation(&self, tree: &TreeId) -> Result<Lease> {
        load(&self.lock().db, tree)
    }

    pub(crate) fn transfer(&self, from: &TicketId, stack: &Stack, bundle: bool) -> Result<()> {
        let mut locked = self.lock();
        let tx = locked
            .db
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .map_err(invalid)?;
        let req = &stack.request;
        let ready = format!("stack:ready:{}", stack.child_branch);
        let (ticket, branch) = match stack.phase {
            Phase::Starting => (&req.parent, "stack:starting"),
            Phase::Running => (&stack.child, "stack:running"),
            Phase::Paused => (&stack.child, "stack:paused"),
            Phase::Repair => (&req.parent, "stack:repair"),
            Phase::Ready => (&stack.child, ready.as_str()),
        };
        let changed=tx.execute("UPDATE trees SET ticket=?4,branch=?5 WHERE id=?1 AND state='leased' AND session=?2 AND ticket=?3 AND leased_at=?6",
            params![req.tree.as_str(),req.session.as_str(),from.as_str(),ticket.as_str(),branch,stack.leased_at]).map_err(invalid)?;
        if changed != 1 {
            return Err(Error::Conflict("Another lease now owns this tree".into()));
        }
        save(
            &tx,
            &req.tree,
            &req.session,
            ticket,
            &Lease {
                bundle,
                stack: Some(stack.clone()),
            },
        )?;
        tx.commit().map_err(invalid)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_fresh_or_stale_lease_cannot_inherit_the_previous_claim() {
        let db = ignite_store::local::open_in_memory().unwrap();
        let tree = TreeId::new("tree-01").unwrap();
        let session = SessionId::new("local_a").unwrap();
        let ticket = TicketId::new("t.1").unwrap();
        db.execute(
            "INSERT INTO trees(id,path,kind,state,ticket,session,branch,leased_at)
            VALUES('tree-01','here','ticket','leased','t.1','local_a','topic','first')",
            [],
        )
        .unwrap();
        assert!(!load(&db, &tree).unwrap().bundle);
        guard(&db, &tree, &session, &ticket).unwrap();
        assert!(load(&db, &tree).is_err());
        finish_claim(&db, &tree, &session, &ticket).unwrap();
        assert!(!load(&db, &tree).unwrap().bundle);
        guard(&db, &tree, &session, &ticket).unwrap();
        claim_bundle(&db, &tree, &session, &ticket).unwrap();
        claim_bundle(&db, &tree, &session, &ticket).unwrap();
        assert!(load(&db, &tree).unwrap().bundle);
        assert!(claim_bundle(&db, &tree, &SessionId::new("other").unwrap(), &ticket).is_err());
        db.execute("UPDATE trees SET leased_at='second'", [])
            .unwrap();
        assert!(load(&db, &tree).is_err());
        db.execute("UPDATE trees SET branch='another'", []).unwrap();
        assert!(!load(&db, &tree).unwrap().bundle);
        db.execute("UPDATE trees SET branch='stack:running'", [])
            .unwrap();
        assert!(load(&db, &tree).is_err());
    }
}
