//! The passes of one landing that run outside its gate, such as its replays, read the hub's
//! discovery signals once for the inputs a family is listed from.

use std::sync::atomic::{AtomicUsize, Ordering};

use ignite_core::score::shares::StageHistory;

use super::*;
use crate::checks::GateHistory;
use crate::land::env::{ChecksGate, GateTree, LandGate as _};

const STAGED: &str = "[family.unit]\nkind = \"regression\"\nadapter = \"jsonl\"\n\
                      platforms = \"any\"\nalways = true\nlist = \"lister --{stage}\"\n\
                      run = \"runner {checks}\"\ninputs = [\"src\"]\n";

#[test]
fn repeated_passes_of_a_landing_read_the_discovery_signals_and_listing_once() {
    let reads = Arc::new(AtomicUsize::new(0));
    let signals = Arc::new(Mutex::new(Some(StageHistory::default())));
    let history = FakeHistory {
        signals: signals.clone(),
        stage_reads: reads.clone(),
        ..FakeHistory::default()
    };
    let mut world = world(STAGED, &["src/a.py"], history);
    world.ctx.config.gate.zero_extra_builds = true;
    world.ctx.config.candidate.enabled = true;
    world.ctx.config.gate.family_shares = true;
    *world.launcher.listing.lock().unwrap() = r#"{"check":"unit:a"}"#.into();
    let gate = ChecksGate {
        checks: world.checks.clone(),
    };
    let tree = GateTree {
        tree: TreeId::new("tree-01").unwrap(),
        path: world.dir.clone(),
    };
    let mut options = options(false);
    let ticket = TicketId::new("tk.7").unwrap();
    options.ticket = Some(ticket.clone());
    let pass = || {
        let verdicts = gate.run_checks(&world.ctx, &tree, &[name("unit:a")], &options);
        assert_eq!(verdicts[0].outcome, Outcome::Pass, "{verdicts:?}");
        (
            reads.load(Ordering::SeqCst),
            world.launcher.commands("lister").len(),
        )
    };
    let landing = Arc::new(GateHistory::default());
    gate.share_history(&ticket, &landing);

    assert_eq!(pass(), (1, 1));
    // Another landing's result reaches the record. This landing keeps what it read, so the
    // listing made from it still holds.
    *signals.lock().unwrap() = Some(StageHistory {
        failed_30d: ["unit:a".to_owned()].into(),
        ..StageHistory::default()
    });
    assert_eq!(pass(), (1, 1));

    // The tip moved within the family's inputs, so the signals and the listing are read anew.
    // A request that fails then is made again by the next pass.
    world
        .git
        .set_object("src", Oid::new("b".repeat(40)).unwrap());
    *signals.lock().unwrap() = None;
    assert_eq!(pass(), (2, 2));
    *signals.lock().unwrap() = Some(StageHistory::default());
    assert_eq!(pass().0, 3);
    assert_eq!(pass().0, 3);

    // Once the landing ends, nothing of what it read is used.
    drop(landing);
    assert_eq!(pass().0, 4);
}
