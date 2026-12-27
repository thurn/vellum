//! Sends a verifier's train evidence in bounded parts (see
//! `ignite_core::tipround::shared::train::upload`).

use std::collections::BTreeSet;

pub(super) use ignite_core::tipround::shared::train::upload::Upload;
use ignite_core::tipround::shared::train::upload::{PART_BYTES, Part};
use ignite_core::tipround::shared::train::{Action, Response};
use ignite_core::traits::{Error, Result};

use super::{Claim, send};
use crate::server::Context;

/// How many times one part is sent again after the connection carrying it failed. The hub
/// keeps the parts it has, so each try resends one part, not the evidence.
const PART_RETRIES: u32 = 3;

/// Sends `upload` under the claim's lease: whole if it fits in one part, and otherwise part by
/// part, skipping the parts the hub already holds. Returns the hub's reply to the request that
/// completed the evidence.
pub(super) fn deliver(ctx: &Context, claim: &Claim, upload: &Upload) -> Result<Response> {
    let parts = upload.parts(PART_BYTES);
    let whole = || {
        claim.with_lease(ctx, |lease| {
            send(
                ctx,
                Action::Evidence {
                    lease,
                    evidence: upload.evidence.clone(),
                    relisted: upload.relisted,
                },
            )
            .map(|(_, response)| response)
        })
    };
    deliver_parts(&parts, whole, |part| {
        claim.with_lease(ctx, |lease| {
            send(
                ctx,
                Action::EvidencePart {
                    lease,
                    part: part.clone(),
                },
            )
            .map(|(_, response)| response)
        })
    })
}

/// The order of [`deliver`], apart from the hub. `whole` sends the evidence in one request.
pub(super) fn deliver_parts(
    parts: &[Part],
    whole: impl FnOnce() -> Result<Response>,
    mut send_part: impl FnMut(&Part) -> Result<Response>,
) -> Result<Response> {
    if parts.len() <= 1 {
        return whole();
    }
    let mut held = BTreeSet::new();
    let mut first = true;
    for part in parts {
        if held.contains(&part.index) {
            continue;
        }
        let mut tries = 0;
        let response = loop {
            match send_part(part) {
                Ok(response) => break response,
                Err(Error::Unreachable(reason)) if tries < PART_RETRIES => {
                    tries += 1;
                    eprintln!(
                        "ignite: train evidence part {} of {} was not delivered ({reason}); \
                         sending it again",
                        part.index + 1,
                        part.count
                    );
                }
                // A hub older than the parts rejects the action it does not know.
                Err(Error::Invalid(reason)) if first && reason.contains("unknown variant") => {
                    return whole();
                }
                Err(error) => return Err(error),
            }
        };
        first = false;
        if response.evidence_parts.is_empty() {
            return Ok(response);
        }
        held = response.evidence_parts.into_iter().collect();
    }
    Err(Error::Conflict(
        "the hub still lacks parts of the train evidence after all were sent".into(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ignite_core::config::Os;
    use ignite_core::tipround::shared::train::{Evidence, Pin, Status, TrainId, VERSION};
    use std::cell::RefCell;

    fn upload() -> Upload {
        Upload {
            evidence: Evidence {
                pin: Pin {
                    train: TrainId(6),
                    generation: 2,
                    head: "a".repeat(40).parse().unwrap(),
                },
                platform: Os::Macos,
                policy_hash: "cd".repeat(32).parse().unwrap(),
                listing_complete: true,
                required: vec![],
                passed: vec![],
                failed: vec![],
                dropped_witnesses: (0..100)
                    .map(|i| format!("unit:check{i}").parse().unwrap())
                    .collect(),
                deferred: vec![],
                incomplete: vec![],
                failed_listings: Vec::new(),
                listing_failures: std::collections::BTreeMap::new(),
            },
            relisted: false,
        }
    }

    fn reply(held: Vec<u32>) -> Response {
        let mut response: Response = serde_json::from_value(serde_json::json!({
            "version": VERSION,
            "status": Status::default(),
        }))
        .unwrap();
        response.evidence_parts = held;
        response
    }

    /// A hub that stores parts, joins them once it has all, and drops the connection on the
    /// sends `broken` names (counted from 0).
    fn hub(count: u32, broken: &[usize]) -> impl FnMut(&Part) -> Result<Response> {
        let held = RefCell::new(BTreeSet::new());
        let mut sends = 0;
        let broken = broken.to_vec();
        move |part: &Part| {
            sends += 1;
            if broken.contains(&(sends - 1)) {
                return Err(Error::Unreachable("io: Broken pipe".into()));
            }
            held.borrow_mut().insert(part.index);
            let held = held.borrow();
            Ok(reply(if held.len() == count as usize {
                vec![]
            } else {
                held.iter().copied().collect()
            }))
        }
    }

    /// On December 17 a broken pipe lost the whole of a macOS evidence post and the next round
    /// listed and sent everything again. A dropped part is now sent again alone.
    #[test]
    fn a_dropped_connection_resends_only_the_lost_part() {
        let parts = upload().parts(500);
        let count = parts[0].count;
        assert!(count > 3, "{count}");
        let sent = RefCell::new(Vec::new());
        let mut hub = hub(count, &[2]);
        let response = deliver_parts(
            &parts,
            || panic!("evidence in parts is not sent whole"),
            |part| {
                sent.borrow_mut().push(part.index);
                hub(part)
            },
        )
        .unwrap();
        assert!(response.evidence_parts.is_empty());
        let mut expected: Vec<u32> = (0..count).collect();
        expected.insert(2, 2);
        assert_eq!(*sent.borrow(), expected);
    }

    /// A later round with the same evidence skips the parts the hub kept from the round whose
    /// upload failed.
    #[test]
    fn a_retry_skips_the_parts_the_hub_holds() {
        let parts = upload().parts(500);
        let count = parts[0].count;
        let sent = RefCell::new(Vec::new());
        let response = deliver_parts(
            &parts,
            || panic!("evidence in parts is not sent whole"),
            |part| {
                sent.borrow_mut().push(part.index);
                // The hub held every part but the last from an earlier round.
                Ok(reply(if part.index + 1 == count {
                    vec![]
                } else {
                    (0..count - 1).collect()
                }))
            },
        )
        .unwrap();
        assert!(response.evidence_parts.is_empty());
        assert_eq!(*sent.borrow(), vec![0, count - 1]);
    }

    #[test]
    fn small_evidence_and_an_older_hub_send_it_whole() {
        let small = upload().parts(PART_BYTES);
        let whole = deliver_parts(&small, || Ok(reply(vec![7])), |_| panic!("one part"));
        assert_eq!(whole.unwrap().evidence_parts, vec![7]);
        let parts = upload().parts(500);
        let older = deliver_parts(
            &parts,
            || Ok(reply(vec![9])),
            |_| Err(Error::Invalid("400 unknown variant `evidence_part`".into())),
        );
        assert_eq!(older.unwrap().evidence_parts, vec![9]);
    }
}
