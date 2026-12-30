//! A batch's recorded cost stays near its family's claim length, whatever its checks cost.

use super::*;

/// A family of thousands of cheap checks, a few of which cost a large part of a claim, is cut so
/// that no batch passes the claim by more than its last check, and every check runs once.
#[test]
fn no_batch_of_a_long_claim_passes_it_by_more_than_one_check() {
    const CLAIM: f64 = 300.0;
    const DEAR: f64 = 47.0;
    let world = World::new();
    let tip = commit("bbbb000");
    world.land(&tip);
    let checks = costed(&world, 9_000, 0.1);
    let mut costs: BTreeMap<CheckName, f64> =
        checks.iter().map(|c| (c.check.clone(), 0.1)).collect();
    // Ten in a row would alone fill a batch and a half.
    for check in checks.iter().skip(4_000).take(10) {
        world.hub.set_check_cost(check.check.as_str(), DEAR);
        costs.insert(check.check.clone(), DEAR);
    }
    world.work.set_checks(&tip, checks);
    world
        .work
        .tip_claim_seconds
        .lock()
        .unwrap()
        .insert("unit".to_owned(), CLAIM);
    let mut ctx = world.ctx("m-1");
    ctx.config.tip.seconds = 10_000.0;

    world.verifier().verify(&ctx, &tip).unwrap();

    let batches: Vec<Vec<CheckName>> = world.work.runs().into_iter().map(|r| r.2).collect();
    let totals: Vec<f64> = batches
        .iter()
        .map(|names| names.iter().map(|name| costs[name]).sum())
        .collect();
    assert!(totals.iter().all(|t| *t < CLAIM + DEAR), "{totals:?}");
    // Each batch pays the family's start-up again, so there are no more than the claim needs.
    assert_eq!(batches.len(), 5, "{totals:?}");
    let mut ran: Vec<CheckName> = batches.concat();
    ran.sort();
    assert_eq!(ran, costs.into_keys().collect::<Vec<_>>());
}
