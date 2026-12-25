//! What workers see when scheduler admission prevents a command from starting.

use super::*;
use crate::sched::{GrantRequest, Limits, Scheduler};
use ignite_core::capacity::Floor;
use ignite_core::protocol::Class;

/// The test runs the real admission ledger with fixed machine readings.
struct AdmissionHost;

impl ignite_os::hostcpu::HostCpu for AdmissionHost {
    fn cores(&self) -> u32 {
        12
    }

    fn busy(&self) -> std::io::Result<f64> {
        Ok(0.0)
    }

    fn free_memory_mb(&self) -> std::io::Result<u64> {
        Ok(1536)
    }
}

fn admission_queue(
    clock: Arc<ignite_core::fakes::FakeClock>,
    resource: bool,
    memory_mb: Option<u64>,
) -> (Scheduler, GrantRequest) {
    let scheduler = Scheduler::new(
        Limits {
            cores: 12,
            reserved: 0,
            tip_build: 0,
            floor: Floor::default(),
            one_session: false,
            resources: BTreeMap::new(),
        },
        clock,
        Arc::new(AdmissionHost),
    );
    scheduler.sample();
    let ask = GrantRequest {
        class: Class::Agent,
        cores: 20,
        resources: if resource {
            vec!["listing-slot".to_owned()]
        } else {
            Vec::new()
        },
        memory_mb,
        shrinks: false,
        grows: false,
        cores_file: None,
        reserve: None,
        priority_ticket: None,
        urgency: None,
        run: false,
        beside: None,
    };
    scheduler
        .try_acquire(&GrantRequest {
            class: Class::Batch,
            cores: 8,
            memory_mb: None,
            ..ask.clone()
        })
        .unwrap();
    if !resource && memory_mb.is_none() {
        scheduler
            .try_acquire(&GrantRequest {
                class: Class::Land,
                cores: 4,
                ..ask.clone()
            })
            .unwrap();
    }
    assert_eq!(
        scheduler
            .status()
            .classes
            .iter()
            .find(|c| c.class == Class::Agent)
            .unwrap()
            .running,
        0
    );

    (scheduler, ask)
}

#[test]
fn expiration_records_the_actual_admission_blocker_in_the_stall_and_release() {
    use crate::steps::{Kind, Steps, Work};

    let worker = session("cli-claude-00000001");
    for (step, resource, memory_mb, expected) in [
        (None, false, None, "shared core pool exhausted (12 of 12"),
        (
            Some("listing family cards"),
            false,
            None,
            "shared core pool exhausted (12 of 12",
        ),
        (
            Some("listing family cards"),
            true,
            None,
            "resource `listing-slot` at capacity",
        ),
        (
            Some("listing family cards"),
            false,
            Some(2048),
            "memory budget (1536 MiB available, 2048 MiB estimated)",
        ),
    ] {
        let (rig, fake) = waiting_on_test("wait T-1", step);
        let (scheduler, ask) = admission_queue(rig.clock.clone(), resource, memory_mb);
        let steps = Steps::new(rig.clock.clone());
        let activity = steps.begin(Kind::Verb("test".to_owned()), Work::default());
        let _entered = activity.enter();
        fake.set_check(&worker, SessionCheck::WaitingForVerb);
        // This closure first runs after the scheduler tries to grant the request. Keep it
        // queued while the fake clock takes the worker through detection and release.
        assert!(
            scheduler
                .acquire_until(&ask, &|| {
                    let waits = activity.admission_waits();
                    assert_eq!(waits.len(), 1);
                    lock(&rig.host.verbs).get_mut(&worker).unwrap()[0].admission_waits = waits;
                    rig.clock.advance(STUCK_COMMAND_S);
                    tick(&rig);
                    let saved = rig.headless_dispatch.pool.with_database(|db| {
                        ignite_store::local::pool::setting(db, "cli_dispatch_state")
                            .unwrap()
                            .unwrap()
                    });
                    let saved: serde_json::Value = serde_json::from_str(&saved).unwrap();
                    let stall = saved["stalls"][worker.as_str()]["stuck"]["what"]
                        .as_str()
                        .unwrap();
                    let check = |message: &str| {
                        for part in [
                            "Subprocess has not started",
                            "20 cores for agent work (target)",
                            expected,
                        ] {
                            assert!(message.contains(part), "{part} missing from {message}");
                        }
                        if let Some(step) = step {
                            assert!(message.contains(step), "{step} missing from {message}");
                        }
                    };
                    check(stall);
                    rig.clock.advance(IDLE_AFTER_MESSAGE_S);
                    tick(&rig);
                    let reasons = lock(&rig.host.release_reasons);
                    assert_eq!(reasons.len(), 1);
                    check(&reasons[0].0);
                    true
                })
                .is_none()
        );
        assert!(
            activity.admission_waits().is_empty(),
            "the request was withdrawn"
        );
    }
}
