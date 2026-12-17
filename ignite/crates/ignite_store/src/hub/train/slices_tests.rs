//! A train verifier's CPU slices under one lease.

use super::*;

/// Reporting incomplete evidence settles the verifier's slice, so the same round can reserve the
/// next slice without ending, listing again and uploading again.
#[test]
fn incomplete_evidence_starts_the_next_slice_under_the_same_lease() {
    let mut conn = hub::open_in_memory().unwrap();
    let mut pin = start(&mut conn);
    let mut changed = policy(&conn).unwrap().unwrap();
    changed.candidate.budget_cpu_minutes = 1;
    publish(&conn, &changed).unwrap();
    pin.generation += 1;
    let lease = claim(&mut conn, &linux(), &pin, Operation::Verify(Os::Linux), NOW);
    let verify = |request| {
        command(Action::Verify {
            lease: lease.clone(),
            request: Box::new(request),
        })
    };
    let serial = apply_by(
        &mut conn,
        &linux(),
        &verify(Command::Begin {
            commit: pin.head.clone(),
            platform: Os::Linux,
        }),
        NOW,
    )
    .unwrap()
    .serial
    .unwrap();
    let reserve = |conn: &mut Connection, name: &str| {
        apply_by(
            conn,
            &linux(),
            &verify(Command::Attempt {
                serial,
                request: Box::new(Command::Reserve {
                    platform: Os::Linux,
                    commit: pin.head.clone(),
                    checks: vec![(name.parse().unwrap(), 40.)],
                }),
            }),
            NOW,
        )
        .unwrap()
    };
    assert_eq!(reserve(&mut conn, "unit:first").admitted, 1);
    assert!(reserve(&mut conn, "unit:second").shortfall.is_some());
    let Action::Evidence { evidence, .. } = report(&conn, &lease, Os::Linux, true) else {
        unreachable!()
    };
    let incomplete = Evidence {
        passed: Vec::new(),
        ..evidence
    };
    send(
        &mut conn,
        &linux(),
        Action::Evidence {
            lease: lease.clone(),
            evidence: incomplete,
            relisted: false,
        },
        NOW,
    )
    .unwrap();
    assert_eq!(reserve(&mut conn, "unit:second").admitted, 1);
}
