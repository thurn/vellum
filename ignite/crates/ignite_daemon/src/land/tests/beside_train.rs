//! A historical culprit search gives the machine to a round that verifies a release train, and
//! goes on after it. On December 24, 2026 such searches built for 34 minutes beside the first
//! round of train 35, on the machine that verified it.

use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

use ignite_core::protocol::client::{Exit, Reply, Request};
use ignite_core::traits::Hub;
use ignite_store::hub::tickets;

use super::base::attribution_runner;
use super::verdict::{land_on_tip, search_world};
use crate::handles::Waited;
use crate::land::attribution;
use crate::server::{Context, Verb};
use crate::steps;
use crate::tip::{ROUND_VERB, TipLoop, TipRoundVerb};

/// Only ends a test in which something never happens.
const HANG_S: u32 = 60;

/// A round that verifies a train until the test ends it.
struct Round(Mutex<mpsc::Receiver<()>>);

impl Verb for Round {
    fn name(&self) -> &str {
        ROUND_VERB
    }

    fn run(&self, _: &Context, _: &Request) -> Reply {
        let _ = self.0.lock().unwrap().recv();
        Reply::text(Exit::Success, "verified")
    }
}

#[test]
fn a_search_stops_for_a_trains_round_and_finishes_after_it_with_the_probes_it_had() {
    let world = search_world();
    land_on_tip(&world, &[("b.txt", "passing")]);
    let (first_bad, _) = land_on_tip(&world, &[("b.txt", "broken")]);
    let (tip, _) = land_on_tip(&world, &[("c.txt", "later")]);
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    let reply = world.land_as("tree-01", "local_a");
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let pending = world.hub.next_landing_attribution().unwrap().unwrap();
    let probes = || world.gate.checks_runs.lock().unwrap().clone();
    let before = probes().len();

    // The first probe runs until the search is asked to stop.
    let (started, starts) = mpsc::channel();
    *world.gate.on_historical_check.lock().unwrap() = Some(Box::new(move || {
        started.send(()).unwrap();
        let search = steps::current().expect("the search has an activity");
        assert!(search.wait_stop_requested(Duration::from_secs(HANG_S.into())));
    }));
    let (verb, server) = attribution_runner(&world);
    let mut active = None;
    verb.drive(&world.ctx, &server, &mut active).unwrap();
    starts
        .recv_timeout(Duration::from_secs(HANG_S.into()))
        .unwrap();
    let (search, _) = server.running_internal(attribution::NAME).unwrap();
    TipLoop::stop_idle_work(&server);
    let activity = server.steps().by_handle(&search).unwrap();
    assert!(!activity.stop_requested(), "no train verifies here yet");

    let (end, ended) = mpsc::channel();
    let round = Request {
        verb: ROUND_VERB.to_owned(),
        args: vec![tip.to_string(), "0".into(), "35".into(), "1".into()],
        cwd: world.ctx.repo.clone(),
        session: None,
        wait_s: 0,
        pid: None,
    };
    let round = server.start_internal(Arc::new(Round(Mutex::new(ended))), round);
    assert!(TipRoundVerb::verifies_train(&server));
    TipLoop::stop_idle_work(&server);
    let Waited::Done(reply) = server.handles().wait(&search, HANG_S, None) else {
        panic!("the search must stop for the train");
    };
    assert!(reply.text.starts_with("stopped"), "{}", reply.text);

    // While the round goes on, the search runs nothing more and stays queued.
    for _ in 0..2 {
        verb.drive(&world.ctx, &server, &mut active).unwrap();
        assert!(active.is_none());
    }
    assert!(server.running_internal(attribution::NAME).is_none());
    assert_eq!(probes().len(), before + 1);
    assert_eq!(
        world.hub.next_landing_attribution().unwrap(),
        Some(pending.clone())
    );

    end.send(()).unwrap();
    server.handles().wait(&round, HANG_S, None);
    verb.drive(&world.ctx, &server, &mut active).unwrap();
    let (search, _) = server.running_internal(attribution::NAME).unwrap();
    let Waited::Done(reply) = server.handles().wait(&search, HANG_S, None) else {
        panic!("the search must finish after the round");
    };
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let after = probes().split_off(before);
    assert!(after.len() > 1);
    assert!(!after[0].1.is_empty());
    assert!(
        after[1..].iter().all(|(_, ran)| ran.is_empty()),
        "a finished probe ran again: {after:?}"
    );
    assert!(world.hub.next_landing_attribution().unwrap().is_none());
    let db = world.hub.regression_db.lock().unwrap();
    let ticket = tickets::load(db.as_ref().unwrap(), pending.ticket.as_str())
        .unwrap()
        .unwrap();
    assert!(ticket.body.contains(&format!("first bad {first_bad}")));
}
