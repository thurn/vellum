//! A successor runs only while the same session holds its parent. Keep
//! the parent gate and the speculative work in separate checkouts. The
//! parent receipt atomically transfers the claim, even after rollback.
use super::{
    Answer, Claim, Connection, Landed, Operation, Request, Response, Status, Ticket, Timestamp,
    Transaction, TransactionBehavior, Value, adaptive, apply_in, body, conflict, free_worker,
    holds, label, load, queue, same_machine, set_columns, sql_failure, store_failure, take,
};
use ignite_core::ids::{Seq, TicketId};
use ignite_core::protocol::hub::{StackAction, StackReply, StackRequest};
use ignite_core::protocol::tickets::{REVERTED_KEY, TicketType};
use ignite_store::hub::{feed, fleet};
use rusqlite::{OptionalExtension, params};
use serde_json::json;

fn owner(ticket: &Ticket, req: &StackRequest) -> bool {
    ticket.session.as_ref() == Some(&req.session)
        && ticket.machine.as_ref() == Some(&req.machine)
        && ticket.tree.as_ref() == Some(&req.tree)
}

fn eligible(ticket: &Ticket) -> bool {
    ticket.ticket_type == TicketType::Task
        && ticket.parent.is_some()
        && !ticket.metadata.contains_key(REVERTED_KEY)
        && !ticket.labels.iter().any(|l| {
            matches!(
                l.as_str(),
                "justiciar" | "regression" | "migration" | "shared-interface" | "audit"
            )
        })
}

// The records uploader can trail the final landing. Include delayed
// charges in the decision, even after a handoff or a later reversion, and
// count a landed stack's wait as saved once its records show work, even if
// they arrived after the receipt. Only stacks that ended within the last
// day count: a refused proposal records nothing, so a window over all
// history would stop speculation for good after one early loss.
// This runs on the proposal's read snapshot, before taking a writer.
fn totals(conn: &Connection, now: Timestamp) -> Result<(f64, f64), Response> {
    conn.query_row(
        "WITH costs AS (
        SELECT s.*,
        s.failed OR EXISTS(SELECT 1 FROM dispatch_stack_parts p
            JOIN tickets t ON t.id=p.member WHERE p.parent=s.parent AND
              (t.status!='closed' OR json_type(t.metadata,'$.reverted') IS NOT NULL
               OR json_extract(t.landed,'$.commits[#-1]') IS NOT p.landed)) AS discarded,
        max(s.cpu_s,coalesce((SELECT sum(r.cpu_s) FROM records r
           WHERE r.ticket IN (s.parent,s.child) AND r.tree=s.tree
             AND r.session=s.session AND r.machine=s.machine AND r.class!='land'
             AND r.at>=s.started AND r.at<=s.ended),0)) AS charged
        FROM dispatch_stack_costs s WHERE julianday(s.ended)>=julianday(?1)-1)
        SELECT coalesce(sum(iif(discarded,charged,0)),0),
               coalesce(sum(iif(discarded OR charged<=0,0,
                 max(wait_saved_s,(julianday(ended)-julianday(started))*86400))),0) FROM costs",
        [now.to_string()],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )
    .map_err(sql_failure)
}

// Return the last commit of the slice while its receipts are current.
// If a repair replaced one, use the newest successful repair instead.
fn current(
    conn: &Connection,
    parent: &str,
    published: &str,
) -> Result<ignite_core::ids::Commit, Response> {
    let (count, invalid, repair): (i64, i64, Option<String>) = conn
        .query_row(
            "WITH parts AS (SELECT p.landed AS prior,t.landed_at,
             json_extract(t.landed,'$.commits[#-1]') AS actual,
             t.status!='closed' OR json_type(t.metadata,'$.reverted') IS NOT NULL AS bad
         FROM dispatch_stack_parts p JOIN tickets t ON t.id=p.member WHERE p.parent=?1)
         SELECT count(*),count(*) FILTER (WHERE actual IS NULL OR bad),
           (SELECT actual FROM parts WHERE prior!=actual ORDER BY landed_at DESC LIMIT 1)
         FROM parts",
            [parent],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .map_err(sql_failure)?;
    if count == 0 || invalid != 0 {
        return Err(conflict(
            "A parent reopened or reverted. Keep the child branch and wait for a verified repair.",
            None,
        ));
    }
    repair
        .as_deref()
        .unwrap_or(published)
        .parse()
        .map_err(|_| conflict("The parent has no current landing", None))
}

fn propose(
    conn: &Connection,
    req: &StackRequest,
    now: Timestamp,
) -> Result<(Seq, TicketId), Response> {
    let tx = conn.unchecked_transaction().map_err(sql_failure)?;
    let fail = |e| store_failure(&e);
    let ticket = load(&tx, req.parent.as_str())?;
    holds(&ticket, &req.session)?;
    if !owner(&ticket, req) || !eligible(&ticket) || !adaptive::enabled(&tx).map_err(fail)? {
        return Err(conflict(
            "Speculation needs adaptive dispatch and your own ordinary ticket",
            Some(&ticket),
        ));
    }
    let busy:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM dispatch_stacks WHERE (parent=?3 OR (session=?1 AND machine=?2 AND published IS NULL)))",
          params![req.session.as_str(),req.machine.as_str(),ticket.id.as_str()],|r|r.get(0)).map_err(sql_failure)?;
    if busy {
        return Err(conflict("Only one successor can run at a time", None));
    }
    let (discarded, saved) = totals(&tx, now)?;
    if discarded > saved {
        return Err(conflict(
            "Speculation stopped because discarded CPU exceeded wait saved",
            None,
        ));
    }
    let lane = label(&ticket.labels, "lane:")
        .filter(|lane| !lane.is_empty())
        .ok_or_else(|| conflict("The ticket has no worker lane", Some(&ticket)))?;
    let provider: Option<String> = tx
        .query_row(
            "SELECT provider FROM tickets WHERE id=?1",
            [ticket.id.as_str()],
            |r| r.get(0),
        )
        .map_err(sql_failure)?;
    let child = queue::candidate_for_chain(
        &tx,
        (lane, ticket.parent.as_ref()),
        &req.machine,
        &req.session,
        provider.as_deref(),
        now,
        req.pressure.as_ref(),
    )
    .map_err(fail)?
    .ok_or_else(|| conflict("No ready successor in this lane. Use ordinary land.", None))?
    .ticket;
    let next = load(&tx, child.as_str())?;
    if !eligible(&next)
        || next.parent != ticket.parent
        || next.metadata.contains_key(super::SAVED_BRANCH)
        || next.landed.is_some()
    {
        return Err(conflict(
            "Only a ready sibling with no previous work may be stacked",
            None,
        ));
    }
    Ok((feed::current(&tx).map_err(fail)?, child))
}

fn read(conn: &Connection, request: &StackRequest) -> Result<Option<StackReply>, Response> {
    type Stored = (
        String,
        String,
        String,
        String,
        String,
        bool,
        Option<String>,
        f64,
        f64,
    );
    let raw:Option<Stored>=conn.query_row(
        "SELECT session,machine,tree,original,child,paused,published,discarded_cpu_s,wait_saved_s FROM dispatch_stacks WHERE parent=?1",
        [request.parent.as_str()],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?,r.get(6)?,r.get(7)?,r.get(8)?)))
        .optional().map_err(sql_failure)?;
    let Some((
        session,
        machine,
        tree,
        original,
        child,
        paused,
        published,
        discarded_cpu_s,
        wait_saved_s,
    )) = raw
    else {
        return Ok(None);
    };
    if session != request.session.as_str()
        || machine != request.machine.as_str()
        || tree != request.tree.as_str()
        || original != request.commit.as_str()
    {
        // The row is another worker's or another commit's stack, so this worker's is gone.
        if looks(request.action) {
            return Ok(None);
        }
        return Err(conflict(
            "This stack belongs to another worker or parent commit",
            None,
        ));
    }
    let parent = load(conn, request.parent.as_str())?;
    let child = load(conn, &child)?;
    if !owner(&child, request) {
        return Err(conflict("The successor lease changed", Some(&child)));
    }
    let published = if let Some(tip) = published {
        Some(current(conn, request.parent.as_str(), &tip)?)
    } else {
        if !owner(&parent, request) {
            return Err(conflict("The parent lease changed", None));
        }
        None
    };
    Ok(Some(StackReply {
        child: Some(child.id),
        paused,
        published,
        discarded_cpu_s,
        wait_saved_s,
        gone: false,
    }))
}

// `inspect` and `pause` only look at a stack, so the worker can recover when it is gone.
fn looks(action: StackAction) -> bool {
    matches!(action, StackAction::Inspect | StackAction::Pause)
}

pub(super) fn route(conn: &mut Connection, request: &Request, now: Timestamp) -> Answer {
    let req: StackRequest = body(request)?;
    same_machine(request, &req.machine)?;
    if req.commit.as_str().len() != 40 {
        return Err(conflict(
            "A stack requires the full immutable parent commit",
            None,
        ));
    }
    let proposal = if req.action == StackAction::Begin && read(conn, &req)?.is_none() {
        Some(propose(conn, &req, now)?)
    } else {
        None
    };
    let tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(sql_failure)?;
    if let Some((seq, child)) = proposal {
        let fail = |e| store_failure(&e);
        if feed::current(&tx).map_err(fail)? != seq
            || !adaptive::enabled(&tx).map_err(fail)?
            || fleet::reservation_of(&tx, child.as_str())
                .map_err(fail)?
                .is_some()
        {
            return Err(conflict("The successor is no longer free", None));
        }
        let next = load(&tx, child.as_str())?;
        if next.status != Status::Open || next.assignee.is_some() {
            return Err(conflict("The successor was claimed", Some(&next)));
        }
        tx.execute("INSERT INTO dispatch_stacks(parent,child,machine,session,tree,original,started) VALUES(?1,?2,?3,?4,?5,?6,?7)",
            params![req.parent.as_str(),child.as_str(),req.machine.as_str(),req.session.as_str(),req.tree.as_str(),req.commit.as_str(),now.to_string()]).map_err(sql_failure)?;
        set_columns(
            &tx,
            child.as_str(),
            req.session.as_str(),
            &[
                ("session", json!(req.session)),
                ("machine", json!(req.machine)),
                ("tree", json!(req.tree)),
                ("assignee", json!(req.session)),
            ],
            now,
        )
        .map_err(fail)?;
    }
    let Some(mut current) = read(&tx, &req)? else {
        // A release or close of the parent, or a landing after its successor went elsewhere,
        // deletes the row. Say so in a field the worker can act on, not only in a message.
        if looks(req.action) {
            return Ok(Response::json(
                200,
                &json!(StackReply {
                    child: None,
                    paused: false,
                    published: None,
                    discarded_cpu_s: 0.,
                    wait_saved_s: 0.,
                    gone: true,
                }),
            ));
        }
        return Err(conflict("No pending stack for this ticket", None));
    };
    if req.action == StackAction::Ready && current.published.is_none() && !current.paused {
        tx.execute(
            "UPDATE dispatch_stacks SET ready=1,started=?2 WHERE parent=?1 AND ready=0",
            params![req.parent.as_str(), now.to_string()],
        )
        .map_err(sql_failure)?;
    }
    if req.action == StackAction::Pause && current.published.is_none() && !current.paused {
        measure(&tx, req.parent.as_str(), now, true)?;
        current = read(&tx, &req)?.ok_or_else(|| conflict("The stack disappeared", None))?;
    }
    tx.commit().map_err(sql_failure)?;
    Ok(Response::json(200, &json!(current)))
}

// Only the ticket checkout runs speculative commands. The parent gate
// runs in the spare landing checkout. Count overlap when work was observed.
fn measure(conn: &Connection, id: &str, now: Timestamp, failed: bool) -> Result<(), Response> {
    let cpu:f64=conn.query_row("SELECT coalesce(sum(r.cpu_s),0) FROM dispatch_stacks s JOIN records r ON r.ticket IN (s.parent,s.child)
        WHERE s.parent=?1 AND r.tree=s.tree AND r.session=s.session AND r.machine=s.machine
            AND r.at>=s.started AND r.at<=?2 AND r.class!='land'",params![id,now.to_string()],|r|r.get(0)).map_err(sql_failure)?;
    let updated=conn.execute("UPDATE dispatch_stacks SET paused=?2,ended=?3,discarded_cpu_s=CASE WHEN ?2 THEN ?4 ELSE 0 END,
        wait_saved_s=CASE WHEN ?2 OR ?4=0 THEN 0 ELSE max(0,(julianday(?3)-julianday(started))*86400) END
        WHERE parent=?1 AND ended IS NULL",params![id,failed,now.to_string(),cpu]).map_err(sql_failure)?;
    if updated != 0 {
        conn.execute("INSERT INTO dispatch_stack_costs(parent,child,machine,session,tree,started,ended,failed,cpu_s,wait_saved_s)
            SELECT parent,child,machine,session,tree,started,ended,paused,?2,wait_saved_s FROM dispatch_stacks WHERE parent=?1",
            params![id,cpu]).map_err(sql_failure)?;
        conn.execute("DELETE FROM dispatch_stack_costs WHERE id<=(SELECT max(id)-128 FROM dispatch_stack_costs)",[]).map_err(sql_failure)?;
    }
    Ok(())
}

pub(super) fn finish(
    tx: &mut Transaction,
    landed: &Landed,
    now: Timestamp,
    provider: Option<&str>,
) -> Result<bool, Response> {
    let id = landed.ticket.as_str();
    let active:Option<(String,String,bool)>=tx.query_row("SELECT child,tree,ready FROM dispatch_stacks WHERE parent=?1 AND published IS NULL AND machine=?2 AND session=?3",
        params![id,landed.machine.as_str(),landed.session.as_str()],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).optional().map_err(sql_failure)?;
    // A lost offer before the original worker recorded its local
    // continuation leaves a reservation, never a second live claim.
    let Some((next, tree, true)) = active else {
        if let Some((child, _, false)) = active {
            clear(tx, id, &child, landed.session.as_str(), now)?;
        }
        free_worker(
            tx,
            &landed.machine,
            &landed.session,
            Some(&landed.work.files),
            None,
        )?;
        return Ok(false);
    };
    let parent = load(tx, id)?;
    if parent.status != Status::Closed {
        return Err(conflict("The parent did not close", Some(&parent)));
    }
    // The parent is already on staging. A successor that an operator closed
    // or gave to someone else must not make this receipt fail on every retry,
    // so drop the stack, count the child's work as discarded and free the
    // worker as an ordinary landing would.
    let child = load(tx, &next)?;
    if child.status != Status::Open || child.assignee.as_deref() != Some(landed.session.as_str()) {
        measure(tx, id, now, true)?;
        tx.execute("DELETE FROM dispatch_stacks WHERE parent=?1", [id])
            .map_err(sql_failure)?;
        free_worker(
            tx,
            &landed.machine,
            &landed.session,
            Some(&landed.work.files),
            None,
        )?;
        return Ok(false);
    }
    let tip = landed
        .work
        .commits
        .last()
        .ok_or_else(|| conflict("The stack lacks a landed parent", None))?;
    let receipt = |member: &str, at: &str| {
        tx.execute(
            "INSERT INTO dispatch_stack_parts(parent,member,landed) VALUES(?1,?2,?3)",
            params![id, member, at],
        )
        .map_err(sql_failure)
    };
    if landed.work.bundle.is_empty() {
        receipt(id, tip.as_str())?;
    } else {
        for (member, commit) in landed.work.bundle.iter().zip(&landed.work.commits) {
            receipt(member.ticket.as_str(), commit.as_str())?;
        }
    }
    measure(tx, id, now, false)?;
    tx.execute(
        "UPDATE dispatch_stacks SET published=?2 WHERE parent=?1",
        params![id, tip.as_str()],
    )
    .map_err(sql_failure)?;
    apply_in(
        tx,
        vec![Operation::Claim { id: next.clone() }],
        &landed.session,
        &landed.machine,
        now,
    )?;
    take(
        tx,
        &Claim {
            ticket: child.id,
            session: landed.session.clone(),
            machine: landed.machine.clone(),
            tree: tree
                .parse()
                .map_err(|_| conflict("The stack has an invalid tree", None))?,
            code: None,
        },
        provider,
        now,
    )?;
    tx.execute(
        "UPDATE workers SET ticket=?3 WHERE machine=?1 AND session=?2 AND ticket=?4",
        params![landed.machine.as_str(), landed.session.as_str(), next, id],
    )
    .map_err(sql_failure)?;
    Ok(true)
}

pub(super) fn release(conn: &Connection, ticket: &Ticket, now: Timestamp) -> Result<(), Response> {
    let child: Option<String> = conn
        .query_row(
            "SELECT child FROM dispatch_stacks WHERE parent=?1 AND published IS NULL",
            [ticket.id.as_str()],
            |r| r.get(0),
        )
        .optional()
        .map_err(sql_failure)?;
    let Some(child) = child else {
        return Ok(());
    };
    measure(conn, ticket.id.as_str(), now, true)?;
    let session = ticket.assignee.as_deref().unwrap_or_default();
    clear(conn, ticket.id.as_str(), &child, session, now)
}

fn clear(
    conn: &Connection,
    id: &str,
    child: &str,
    session: &str,
    now: Timestamp,
) -> Result<(), Response> {
    if load(conn, child)?.assignee.as_deref() != Some(session) {
        return Err(conflict("The successor has another owner", None));
    }
    let clear = ["session", "tree", "machine", "assignee"].map(|column| (column, Value::Null));
    set_columns(conn, child, session, &clear, now).map_err(|e| store_failure(&e))?;
    conn.execute("DELETE FROM dispatch_stacks WHERE parent=?1", [id])
        .map_err(sql_failure)?;
    Ok(())
}

#[cfg(test)]
#[path = "dispatch_stack_tests.rs"]
mod tests;
