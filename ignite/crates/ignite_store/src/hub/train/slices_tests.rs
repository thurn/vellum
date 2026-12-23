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

/// A canonical host that does not verify the train still sweeps `master` and helps with portable
/// batches. It never settles a slice, so charging that CPU to the train used up the allowance
/// for good, and the verifier could not reserve even one check.
#[test]
fn a_host_that_does_not_verify_the_train_spends_none_of_its_allowance() {
    let mut conn = hub::open_in_memory().unwrap();
    let mut pin = start(&mut conn);
    let mut changed = policy(&conn).unwrap().unwrap();
    changed.candidate.budget_cpu_minutes = 1;
    changed.candidate.platform_shares = true;
    changed.train_platforms = [Os::Macos].into();
    publish(&conn, &changed).unwrap();
    pin.generation += 1;
    let lease = claim(&mut conn, &mac(), &pin, Operation::Verify(Os::Macos), NOW);
    let verify = |request| {
        command(Action::Verify {
            lease: lease.clone(),
            request: Box::new(request),
        })
    };
    let begin = verify(Command::Begin {
        commit: pin.head.clone(),
        platform: Os::Macos,
    });
    let serial = apply_by(&mut conn, &mac(), &begin, NOW)
        .unwrap()
        .serial
        .unwrap();
    conn.execute(
        "INSERT INTO records(machine,verb,class,queued_s,wall_s,cpu_s,peak_mb,ignite,at)
                  VALUES ('m-a','tip','tip',0,0,1000,0,'x','now')",
        [],
    )
    .unwrap();
    let reserve = verify(Command::Attempt {
        serial,
        request: Box::new(Command::Reserve {
            platform: Os::Macos,
            commit: pin.head.clone(),
            checks: vec![("unit:last".parse().unwrap(), 1.)],
        }),
    });
    let reply = apply_by(&mut conn, &mac(), &reserve, NOW).unwrap();
    assert_eq!((reply.admitted, reply.shortfall), (1, None));
    assert!((status(&conn).unwrap().unwrap().reserved_cpu_s - 1.).abs() < 1e-6);
}
