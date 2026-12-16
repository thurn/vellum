//! A verifier's train evidence that the hub refuses becomes a justiciar ticket at once.
//!
//! On 2026-12-15 jarvis verified release train 1 on macOS three times, each for about an hour,
//! and the hub took none of the evidence: the first post was over the hub's 100 MiB body limit,
//! the second failed the hub's policy check, and the third listed six oracle checks twice. Each
//! refusal ended one tip round with an error in the daemon log. The loop alarm reports a loop
//! only after 20 failed rounds in a row, which at an hour a round is most of a day, so nothing
//! was filed and `master` stayed put until an incident commander read the log. A refusal of
//! evidence that the verifier spent an hour on is a fault in Ignite, not something the next
//! round fixes, so it is reported on the first sighting.

use ignite_core::config::Os;
use ignite_core::protocol::hub::JusticiarReport;
use ignite_core::tipround::shared::train::{Evidence, Pin};
use ignite_core::traits::Error;

use crate::server::Context;

/// Whether `error`, from posting evidence under a lease the verifier held, says the hub refused
/// the evidence itself. A lost lease or a replaced pin is the train moving on, which the next
/// round follows by itself, and an unreachable hub is retried, so neither is reported.
pub(in crate::tip) fn evidence_refused(error: &Error) -> bool {
    match error {
        // Too large to send, or malformed.
        Error::Invalid(_) => true,
        // The hub answers every train refusal with 409. The ones about the lease or the pin
        // name the lease or say the head or generation changed.
        Error::Conflict(reason) => {
            !(reason.contains("lease") || reason.contains("generation changed"))
        }
        _ => false,
    }
}

/// What a refusal's report says about the evidence, kept before the evidence is sent.
pub(in crate::tip) struct Sent {
    pin: Pin,
    platform: Os,
    required: usize,
    passed: usize,
    failed: usize,
    listing_complete: bool,
}

impl Sent {
    pub(in crate::tip) fn of(evidence: &Evidence) -> Self {
        Self {
            pin: evidence.pin.clone(),
            platform: evidence.platform,
            required: evidence.required.len(),
            passed: evidence.passed.len(),
            failed: evidence.failed.len(),
            listing_complete: evidence.listing_complete,
        }
    }
}

/// Files a justiciar ticket for the hub's refusal of `evidence`. Rounds that are refused again
/// on the same pin and platform add nothing to it.
pub(in crate::tip) fn report(ctx: &Context, host: &str, evidence: &Sent, error: &Error) {
    let pin = &evidence.pin;
    let host = if host.is_empty() {
        ctx.machine.as_str()
    } else {
        host
    };
    let report = JusticiarReport {
        subject: format!("train-evidence:{}", evidence.platform),
        title: format!(
            "The hub refuses {host}'s {} evidence for release train {}",
            evidence.platform, pin.train.0
        ),
        details: format!(
            "{host} verified release train {} generation {} (head {}) on {} and the hub refused \
             its evidence ({} required, {} passed, {} failed checks, listing complete: {}):\n\n\
             {error}\n\nThe train cannot promote without this platform's evidence, and every \
             further round on this head ends the same way, so `master` stays where it is until \
             Ignite is fixed. The daemon log on {host} has each refusal.",
            pin.train.0,
            pin.generation,
            pin.head,
            evidence.platform,
            evidence.required,
            evidence.passed,
            evidence.failed,
            evidence.listing_complete,
        ),
        evidence: format!("{}:{}:{}", pin.train.0, pin.generation, pin.head),
        machine: ctx.machine.clone(),
        host: host.to_owned(),
        // The fault is in what Ignite sends or the hub accepts, which any machine can fix.
        on_machine: false,
        person: false,
    };
    if let Err(report_error) = ctx.hub.justiciar(&report) {
        eprintln!("ignite: the refused train evidence was not reported: {report_error}");
    }
}
