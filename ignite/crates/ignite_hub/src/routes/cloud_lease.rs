//! The `staging` lease for a cloud session's landing.
//!
//! A cloud landing used to push without the hub's lease, since the remote refuses a push that
//! lost a race. A landing that holds the lease through its recheck needs the tip to stay where
//! it is, so a cloud landing takes the lease as a fleet landing does.

use rusqlite::Connection;
use serde_json::json;

use ignite_core::protocol::tickets::{LeaseOp, LeaseReply};
use ignite_core::time::Timestamp;
use ignite_store::StoreError;
use ignite_store::hub::cloud_tokens::Grant;

use super::{CloudFiles, cloud_writer, failure};
use crate::routes::Response;

/// The longest a cloud session's landing lease lasts without a renewal, as long as a fleet
/// landing's.
const MAX_LEASE_S: u64 = 180;

/// `POST /cloud/v1/staging-lease`: a [`LeaseOp`] on the integration branch's lease, for the
/// landing of the token's own ticket. The payload is cut to what a landing says of itself, so a
/// session cannot pass for a tip round, and a lease lasts at most [`MAX_LEASE_S`].
pub(super) fn staging_lease(
    conn: &mut Connection,
    grant: &Grant,
    body: &[u8],
    files: &CloudFiles<'_>,
    now: Timestamp,
) -> Response {
    let Ok(mut op) = serde_json::from_slice::<LeaseOp>(body) else {
        return failure(400, "the body must be a lease operation");
    };
    let Some(target) = files.target else {
        return failure(
            503,
            "this hub has no checkout, so it names no staging branch",
        );
    };
    let machine = cloud_writer(grant).machine;
    let own = format!("{machine}:{}", grant.ticket);
    let (LeaseOp::Acquire { holder, .. }
    | LeaseOp::Renew { holder, .. }
    | LeaseOp::Release { holder, .. }) = &op;
    if *holder != own {
        return failure(
            403,
            "a session holds the lease only for its own ticket's landing",
        );
    }
    if let LeaseOp::Acquire { ttl_s, payload, .. } | LeaseOp::Renew { ttl_s, payload, .. } = &mut op
    {
        *ttl_s = (*ttl_s).min(MAX_LEASE_S);
        *payload = payload.as_ref().map(|said| {
            let mut kept = json!({
                "ticket": grant.ticket, "machine": machine, "turn": said["turn"] == true,
            });
            // How long the landing expects its recheck to take, which orders the queue.
            if said["recheck_s"].is_number() {
                kept["recheck_s"] = said["recheck_s"].clone();
            }
            kept
        });
    }
    let name = ignite_core::refname::local_branch(&target.staging);
    match ignite_store::hub::leases::apply(conn, &name, &op, machine.as_str(), now) {
        Ok(LeaseReply::Held(lease)) => Response::json(200, &json!(lease)),
        Ok(LeaseReply::Busy(busy)) => Response::json(409, &json!(busy)),
        Err(StoreError::Rejected(message)) => failure(400, &message),
        Err(error) if error.is_busy() => Response::busy(&error),
        Err(error) => failure(500, &error.to_string()),
    }
}
